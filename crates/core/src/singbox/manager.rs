use crate::error::{AppError, Result};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::process::Child;
use tokio::sync::Mutex;

const WATCHDOG_INTERVAL_SECS: u64 = 5;

pub struct SingBoxManager {
    binary_path: PathBuf,
    config_path: PathBuf,
    child: Arc<Mutex<Option<Child>>>,
}

impl SingBoxManager {
    pub fn new(binary_path: PathBuf, config_path: PathBuf) -> Self {
        Self {
            binary_path,
            config_path,
            child: Arc::new(Mutex::new(None)),
        }
    }

    /// Записывает `config_json` в файл конфига и запускает процесс sing-box.
    pub async fn start(&self, config_json: &serde_json::Value) -> Result<()> {
        // Write the generated config
        if let Some(parent) = self.config_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let config_str = serde_json::to_string_pretty(config_json)?;
        tokio::fs::write(&self.config_path, config_str).await?;

        let mut guard = self.child.lock().await;
        if guard.is_some() {
            return Err(AppError::SingBox("already running".into()));
        }

        let child = tokio::process::Command::new(&self.binary_path)
            .args(["run", "-c"])
            .arg(&self.config_path)
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| AppError::SingBox(format!("failed to spawn: {e}")))?;

        *guard = Some(child);
        tracing::info!("sing-box started");
        Ok(())
    }

    /// Корректно завершает процесс sing-box.
    pub async fn stop(&self) -> Result<()> {
        let mut guard = self.child.lock().await;
        if let Some(mut child) = guard.take() {
            child.kill().await.ok();
            child.wait().await.ok();
            tracing::info!("sing-box stopped");
        }
        Ok(())
    }

    /// Возвращает true, если процесс запущен.
    pub async fn is_running(&self) -> bool {
        let mut guard = self.child.lock().await;
        match guard.as_mut() {
            Some(child) => matches!(child.try_wait(), Ok(None)),
            None => false,
        }
    }

    /// Запускает watchdog-задачу, которая перезапускает sing-box при аварийном завершении.
    pub fn spawn_watchdog(self: Arc<Self>) {
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(WATCHDOG_INTERVAL_SECS)).await;
                let mut guard = self.child.lock().await;
                let dead = match guard.as_mut() {
                    Some(child) => matches!(child.try_wait(), Ok(Some(_))),
                    None => false,
                };
                if dead {
                    tracing::warn!("sing-box exited unexpectedly, restarting...");
                    drop(guard);
                    if let Err(e) = self.restart_inner().await {
                        tracing::error!("failed to restart sing-box: {e}");
                    }
                }
            }
        });
    }

    async fn restart_inner(&self) -> Result<()> {
        self.stop().await?;
        let child = tokio::process::Command::new(&self.binary_path)
            .args(["run", "-c"])
            .arg(&self.config_path)
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| AppError::SingBox(format!("restart failed: {e}")))?;
        *self.child.lock().await = Some(child);
        Ok(())
    }

    pub fn binary_path(&self) -> &Path {
        &self.binary_path
    }
}
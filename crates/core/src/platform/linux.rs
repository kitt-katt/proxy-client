use super::PlatformOps;
use crate::error::{AppError, Result};
use std::process::Command;

pub struct LinuxPlatform;

impl PlatformOps for LinuxPlatform {
    fn is_elevated(&self) -> bool {
        // SAFETY: getuid() всегда безопасен для вызова
        unsafe { libc::getuid() == 0 }
    }

    /// Устанавливает системный DNS через resolvectl (systemd-resolved).
    fn set_dns(&self, server: &str) -> Result<()> {
        let status = Command::new("resolvectl")
            .args(["dns", "tun0", server])
            .status()?;
        if !status.success() {
            return Err(AppError::Platform(format!(
                "resolvectl dns failed (exit {})",
                status.code().unwrap_or(-1)
            )));
        }
        Ok(())
    }

    fn restore_dns(&self) -> Result<()> {
        // auto_route sing-box восстанавливает DNS при удалении TUN-интерфейса
        Ok(())
    }
}
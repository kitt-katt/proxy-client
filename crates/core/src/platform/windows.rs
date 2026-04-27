use super::PlatformOps;
use crate::error::{AppError, Result};
use std::process::Command;

pub struct WindowsPlatform;

impl PlatformOps for WindowsPlatform {
    fn is_elevated(&self) -> bool {
        // Проверка через `net session`: успех только при высоком уровне прав
        Command::new("net")
            .args(["session"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    fn set_dns(&self, server: &str) -> Result<()> {
        let status = Command::new("netsh")
            .args([
                "interface",
                "ip",
                "set",
                "dns",
                "tun0",
                "static",
                server,
            ])
            .status()?;
        if !status.success() {
            return Err(AppError::Platform("netsh set dns failed".into()));
        }
        Ok(())
    }

    fn restore_dns(&self) -> Result<()> {
        let _ = Command::new("netsh")
            .args(["interface", "ip", "set", "dns", "tun0", "dhcp"])
            .status();
        Ok(())
    }
}
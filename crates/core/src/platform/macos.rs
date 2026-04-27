use super::PlatformOps;
use crate::error::{AppError, Result};
use std::process::Command;

pub struct MacosPlatform;

impl PlatformOps for MacosPlatform {
    fn is_elevated(&self) -> bool {
        unsafe { libc::getuid() == 0 }
    }

    fn set_dns(&self, server: &str) -> Result<()> {
        let interfaces = get_active_interfaces()?;
        for iface in &interfaces {
            Command::new("networksetup")
                .args(["-setdnsservers", iface, server])
                .status()?;
        }
        Ok(())
    }

    fn restore_dns(&self) -> Result<()> {
        let interfaces = get_active_interfaces()?;
        for iface in &interfaces {
            Command::new("networksetup")
                .args(["-setdnsservers", iface, "empty"])
                .status()?;
        }
        Ok(())
    }
}

fn get_active_interfaces() -> Result<Vec<String>> {
    let output = Command::new("networksetup")
        .arg("-listallnetworkservices")
        .output()?;
    if !output.status.success() {
        return Err(AppError::Platform("networksetup failed".into()));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    Ok(text
        .lines()
        .skip(1) // первая строка — информационная
        .filter(|l| !l.starts_with('*'))
        .map(|l| l.to_string())
        .collect())
}
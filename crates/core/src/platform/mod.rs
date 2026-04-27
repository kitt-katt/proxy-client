use crate::error::Result;

/// Абстракция над ОС-специфичными операциями настройки сети.
pub trait PlatformOps: Send + Sync {
    fn is_elevated(&self) -> bool;
    fn set_dns(&self, server: &str) -> Result<()>;
    fn restore_dns(&self) -> Result<()>;
}

#[cfg(target_os = "linux")]
pub use linux::LinuxPlatform as CurrentPlatform;

#[cfg(target_os = "macos")]
pub use macos::MacosPlatform as CurrentPlatform;

#[cfg(target_os = "windows")]
pub use windows::WindowsPlatform as CurrentPlatform;

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "macos")]
pub mod macos;

#[cfg(target_os = "windows")]
pub mod windows;

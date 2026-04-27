use proxy_client_core::state::ProxyStatus;
use tauri::{AppHandle, Emitter};

pub const STATUS_CHANGED: &str = "proxy:status";
pub const UPDATE_AVAILABLE: &str = "update:available";
pub const UPDATE_PROGRESS: &str = "update:progress";

pub fn emit_status(app: &AppHandle, status: &ProxyStatus) {
    let _ = app.emit(STATUS_CHANGED, status);
}

pub fn emit_update_available(app: &AppHandle, version: &str) {
    let _ = app.emit(UPDATE_AVAILABLE, version);
}

#[allow(dead_code)]
pub fn emit_update_progress(app: &AppHandle, percent: u8) {
    let _ = app.emit(UPDATE_PROGRESS, percent);
}
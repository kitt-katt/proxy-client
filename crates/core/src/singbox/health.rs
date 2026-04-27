use super::manager::SingBoxManager;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub enum HealthStatus {
    Running,
    Stopped,
    Unknown,
}

pub async fn check(manager: &Arc<SingBoxManager>) -> HealthStatus {
    if manager.is_running().await {
        HealthStatus::Running
    } else {
        HealthStatus::Stopped
    }
}
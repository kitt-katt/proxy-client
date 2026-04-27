use std::sync::Arc;
use tokio::sync::Mutex;

use crate::{
    config::{app_config::AppConfig, proxy_config::ProxyConfig},
    singbox::manager::SingBoxManager,
};

#[derive(Debug, Clone, PartialEq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ProxyStatus {
    Disconnected,
    Connecting,
    Connected,
    Error(String),
}

impl Default for ProxyStatus {
    fn default() -> Self {
        Self::Disconnected
    }
}

pub struct AppState {
    pub config: AppConfig,
    pub proxy_config: Option<ProxyConfig>,
    pub status: ProxyStatus,
    pub auth_token: Option<String>,
}

impl AppState {
    pub fn new(config: AppConfig) -> Self {
        Self {
            config,
            proxy_config: None,
            status: ProxyStatus::Disconnected,
            auth_token: None,
        }
    }
}

pub type SharedState = Arc<Mutex<AppState>>;
pub type SharedManager = Arc<SingBoxManager>;

pub fn new_shared_state(config: AppConfig) -> SharedState {
    Arc::new(Mutex::new(AppState::new(config)))
}
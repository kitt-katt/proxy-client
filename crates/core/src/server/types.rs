use crate::config::proxy_config::ProxyConfig;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthRequest {
    pub app_id: String,
    pub app_version: String,
    /// HMAC-SHA256 от "{app_id}:{app_version}:{timestamp}", подписанный встроенным секретом
    pub app_hmac: String,
    pub timestamp: u64,
    pub license_key: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthResponse {
    pub token: String,
    pub proxy_config: ProxyConfig,
    pub update_manifest: UpdateManifest,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateManifest {
    pub config_version: String,
    pub rules: Vec<RuleUpdateEntry>,
    /// Новый пул доменов (заменяет текущий)
    pub domain_pool: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleUpdateEntry {
    pub name: String,
    pub version: String,
    pub url: String,
    pub sha256: String,
}
use super::{
    client::DomainPoolClient,
    types::{AuthRequest, AuthResponse},
};
use crate::error::Result;
use sha2::{Digest, Sha256};

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
/// Встроенный секрет — в продакшне должен быть обфусцирован и разбит на части по секциям бинарника.
const APP_SECRET: &str = "PLACEHOLDER_SECRET_REPLACE_BEFORE_RELEASE";

/// Аутентифицирует приложение на main-сервере и получает начальную конфигурацию прокси.
///
/// # Заглушка
/// При недоступности сервера возвращает mock-данные — разработка работает без живого сервера.
pub async fn initialize(
    client: &DomainPoolClient,
    app_id: &str,
    license_key: Option<String>,
) -> Result<AuthResponse> {
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let app_hmac = compute_hmac(app_id, APP_VERSION, timestamp);

    let req = AuthRequest {
        app_id: app_id.to_string(),
        app_version: APP_VERSION.to_string(),
        app_hmac,
        timestamp,
        license_key,
    };

    match client.post::<_, AuthResponse>("/v1/auth/init", &req).await {
        Ok(resp) => Ok(resp),
        Err(e) => {
            tracing::warn!("auth request failed ({e}), using stub response");
            Ok(stub_response())
        }
    }
}

fn compute_hmac(app_id: &str, version: &str, timestamp: u64) -> String {
    let message = format!("{app_id}:{version}:{timestamp}:{APP_SECRET}");
    hex::encode(Sha256::digest(message.as_bytes()))
}

fn stub_response() -> AuthResponse {
    use crate::config::proxy_config::{ProxyConfig, ProxyProtocol};
    use super::types::UpdateManifest;

    AuthResponse {
        token: "stub-token".to_string(),
        proxy_config: ProxyConfig {
            server: "127.0.0.1".to_string(),
            port: 443,
            protocol: ProxyProtocol::VlessXtlsReality {
                uuid: "00000000-0000-0000-0000-000000000000".to_string(),
                flow: "xtls-rprx-vision".to_string(),
                server_name: "www.microsoft.com".to_string(),
                public_key: "stub_public_key".to_string(),
                short_id: "00000000".to_string(),
                fingerprint: "chrome".to_string(),
            },
        },
        update_manifest: UpdateManifest {
            config_version: "0.0.0".to_string(),
            rules: vec![],
            domain_pool: None,
        },
    }
}
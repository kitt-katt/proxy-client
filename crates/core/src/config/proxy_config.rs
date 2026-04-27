use serde::{Deserialize, Serialize};

/// Конфигурация прокси-сервера, полученная от main-сервера при инициализации.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProxyConfig {
    pub server: String,
    pub port: u16,
    pub protocol: ProxyProtocol,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum ProxyProtocol {
    VlessXtlsReality {
        uuid: String,
        /// Обычно "xtls-rprx-vision"
        flow: String,
        server_name: String,
        public_key: String,
        short_id: String,
        /// uTLS-отпечаток браузера: "chrome" | "firefox" | "safari" | ...
        fingerprint: String,
    },
    VlessWsTls {
        uuid: String,
        path: String,
        host: String,
    },
    VmessWsTls {
        uuid: String,
        path: String,
        host: String,
        alter_id: u32,
    },
    Trojan {
        password: String,
        server_name: String,
    },
    Hysteria2 {
        password: String,
        server_name: String,
    },
    TuicV5 {
        uuid: String,
        password: String,
        server_name: String,
    },
    Shadowsocks {
        method: String,
        password: String,
    },
}

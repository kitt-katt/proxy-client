use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub routing_mode: RoutingMode,
    /// Упорядоченный список доменов main-сервера; перебираются по очереди при недоступности
    #[serde(default)]
    pub domain_pool: Vec<String>,
    #[serde(default = "default_dns")]
    pub dns_server: String,
    #[serde(default)]
    pub tun_stack: TunStack,
    #[serde(default)]
    pub log_level: LogLevel,
    /// Использовать встроенные гео-наборы правил
    #[serde(default)]
    pub geo_sets: GeoSetConfig,
}

fn default_dns() -> String {
    "8.8.8.8".to_string()
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            routing_mode: RoutingMode::SelectiveProxy {
                use_geo_blocked: true,
                use_custom_proxy: true,
            },
            domain_pool: vec![],
            dns_server: "8.8.8.8".to_string(),
            tun_stack: TunStack::System,
            log_level: LogLevel::Info,
            geo_sets: GeoSetConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RoutingMode {
    /// Весь трафик через прокси
    Global,
    /// Прямое подключение по умолчанию; через прокси только заблокированные и custom-proxy
    SelectiveProxy {
        use_geo_blocked: bool,
        use_custom_proxy: bool,
    },
    /// Прокси по умолчанию; напрямую только госсайты и custom-direct
    SelectiveDirect {
        use_geo_gov: bool,
        use_custom_direct: bool,
    },
}

impl Default for RoutingMode {
    fn default() -> Self {
        RoutingMode::SelectiveProxy {
            use_geo_blocked: true,
            use_custom_proxy: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum TunStack {
    #[default]
    System,
    Gvisor,
    Mixed,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Trace,
    Debug,
    #[default]
    Info,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoSetConfig {
    pub use_geoip_ru_blocked: bool,
    pub use_geosite_ru_blocked: bool,
    pub use_geosite_gov_ru: bool,
}

impl Default for GeoSetConfig {
    fn default() -> Self {
        Self {
            use_geoip_ru_blocked: true,
            use_geosite_ru_blocked: true,
            use_geosite_gov_ru: true,
        }
    }
}
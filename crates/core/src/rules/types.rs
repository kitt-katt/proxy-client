use serde::{Deserialize, Serialize};

/// Формат исходного набора правил sing-box (версия 3)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CustomRuleSet {
    pub version: u8,
    pub rules: Vec<RuleEntry>,
}

impl CustomRuleSet {
    pub fn new() -> Self {
        Self {
            version: 3,
            rules: vec![RuleEntry::default()],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RuleEntry {
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub domain_suffix: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub ip_cidr: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub process_name: Vec<String>,
}

/// Метаданные встроенного бинарного гео-набора правил (.srs файл)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeoRuleSet {
    pub tag: String,
    pub enabled: bool,
    pub path: std::path::PathBuf,
    /// Строка версии из манифеста сервера
    pub version: String,
    /// Временная метка (ISO 8601) последнего успешного обновления
    pub last_updated: Option<String>,
}
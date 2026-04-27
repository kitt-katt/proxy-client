use super::types::CustomRuleSet;
use crate::error::Result;
use std::path::Path;

pub fn load(path: &Path) -> Result<CustomRuleSet> {
    if !path.exists() {
        return Ok(CustomRuleSet::new());
    }
    let data = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&data)?)
}

pub fn save(rule_set: &CustomRuleSet, path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_string_pretty(rule_set)?;
    std::fs::write(path, data)?;
    Ok(())
}

pub fn add_domain_suffix(rule_set: &mut CustomRuleSet, domain: String) {
    let entry = rule_set.rules.get_mut(0);
    match entry {
        Some(e) => {
            if !e.domain_suffix.contains(&domain) {
                e.domain_suffix.push(domain);
            }
        }
        None => {
            let mut entry = super::types::RuleEntry::default();
            entry.domain_suffix.push(domain);
            rule_set.rules.push(entry);
        }
    }
}

pub fn remove_domain_suffix(rule_set: &mut CustomRuleSet, domain: &str) {
    for entry in &mut rule_set.rules {
        entry.domain_suffix.retain(|d| d != domain);
    }
}

/// Создаёт пустой файл набора правил, если он ещё не существует.
pub fn ensure_exists(path: &Path) -> Result<()> {
    if !path.exists() {
        save(&CustomRuleSet::new(), path)?;
    }
    Ok(())
}
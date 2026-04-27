use crate::AppContext;
use proxy_client_core::rules::{
    manager::{add_domain_suffix, load, remove_domain_suffix, save},
    types::CustomRuleSet,
};

fn direct_path() -> std::path::PathBuf {
    AppContext::data_dir()
        .join("sing-box")
        .join("rules")
        .join("custom-direct.json")
}

fn proxy_path() -> std::path::PathBuf {
    AppContext::data_dir()
        .join("sing-box")
        .join("rules")
        .join("custom-proxy.json")
}

#[tauri::command]
pub fn get_custom_direct() -> Result<CustomRuleSet, String> {
    load(&direct_path()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_custom_proxy() -> Result<CustomRuleSet, String> {
    load(&proxy_path()).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_direct_domain(domain: String) -> Result<(), String> {
    let path = direct_path();
    let mut rs = load(&path).map_err(|e| e.to_string())?;
    add_domain_suffix(&mut rs, domain);
    save(&rs, &path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_proxy_domain(domain: String) -> Result<(), String> {
    let path = proxy_path();
    let mut rs = load(&path).map_err(|e| e.to_string())?;
    add_domain_suffix(&mut rs, domain);
    save(&rs, &path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_direct_domain(domain: String) -> Result<(), String> {
    let path = direct_path();
    let mut rs = load(&path).map_err(|e| e.to_string())?;
    remove_domain_suffix(&mut rs, &domain);
    save(&rs, &path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_proxy_domain(domain: String) -> Result<(), String> {
    let path = proxy_path();
    let mut rs = load(&path).map_err(|e| e.to_string())?;
    remove_domain_suffix(&mut rs, &domain);
    save(&rs, &path).map_err(|e| e.to_string())
}
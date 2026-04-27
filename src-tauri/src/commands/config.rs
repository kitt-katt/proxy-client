use crate::AppContext;
use proxy_client_core::{
    config::{app_config::AppConfig, save_app_config},
    state::SharedState,
};
use tauri::State;

#[tauri::command]
pub async fn get_config(state: State<'_, SharedState>) -> Result<AppConfig, String> {
    Ok(state.lock().await.config.clone())
}

#[tauri::command]
pub async fn save_config(
    state: State<'_, SharedState>,
    config: AppConfig,
) -> Result<(), String> {
    let path = AppContext::data_dir().join("app.json");
    save_app_config(&config, &path).map_err(|e| e.to_string())?;
    state.lock().await.config = config;
    Ok(())
}
use crate::AppContext;
use proxy_client_core::{
    rules::manager as rules_manager,
    server::{auth, client::DomainPoolClient, updater},
    state::SharedState,
};
use tauri::State;

#[tauri::command]
pub async fn initialize(
    state: State<'_, SharedState>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    let (domain_pool, app_id) = {
        let s = state.lock().await;
        (s.config.domain_pool.clone(), "app-id-placeholder".to_string())
    };

    let client = DomainPoolClient::new(domain_pool);
    let response = auth::initialize(&client, &app_id, None)
        .await
        .map_err(|e| e.to_string())?;

    let rules_dir = AppContext::data_dir().join("sing-box").join("rules");
    let updated = updater::apply_updates(&client, &response.update_manifest, &rules_dir)
        .await
        .map_err(|e| e.to_string())?;

    // Создаём пустые файлы пользовательских правил, если не существуют
    rules_manager::ensure_exists(&rules_dir.join("custom-direct.json"))
        .map_err(|e| e.to_string())?;
    rules_manager::ensure_exists(&rules_dir.join("custom-proxy.json"))
        .map_err(|e| e.to_string())?;

    if !updated.is_empty() {
        crate::events::emit_update_available(&app, &response.update_manifest.config_version);
    }

    // Обновляем пул доменов, если сервер прислал новый
    let mut s = state.lock().await;
    if let Some(new_pool) = response.update_manifest.domain_pool {
        s.config.domain_pool = new_pool;
    }
    s.proxy_config = Some(response.proxy_config);
    s.auth_token = Some(response.token);

    Ok(())
}
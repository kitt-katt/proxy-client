use crate::AppContext;
use proxy_client_core::{
    singbox::config_gen,
    state::{ProxyStatus, SharedManager, SharedState},
};
use tauri::State;

#[tauri::command]
pub async fn connect(
    state: State<'_, SharedState>,
    manager: State<'_, SharedManager>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    {
        let mut s = state.lock().await;
        if s.status == ProxyStatus::Connected || s.status == ProxyStatus::Connecting {
            return Ok(());
        }
        s.status = ProxyStatus::Connecting;
    }
    crate::events::emit_status(&app, &ProxyStatus::Connecting);

    let config_json = {
        let s = state.lock().await;
        let proxy_cfg = s.proxy_config.as_ref().ok_or("нет конфигурации прокси — сначала выполните initialize")?;
        let rules_dir = AppContext::data_dir().join("sing-box").join("rules");
        config_gen::generate(&s.config, proxy_cfg, &rules_dir)
    };

    manager.start(&config_json).await.map_err(|e| e.to_string())?;

    {
        let mut s = state.lock().await;
        s.status = ProxyStatus::Connected;
    }
    crate::events::emit_status(&app, &ProxyStatus::Connected);
    Ok(())
}

#[tauri::command]
pub async fn disconnect(
    state: State<'_, SharedState>,
    manager: State<'_, SharedManager>,
    app: tauri::AppHandle,
) -> Result<(), String> {
    manager.stop().await.map_err(|e| e.to_string())?;
    {
        let mut s = state.lock().await;
        s.status = ProxyStatus::Disconnected;
    }
    crate::events::emit_status(&app, &ProxyStatus::Disconnected);
    Ok(())
}

#[tauri::command]
pub async fn get_status(state: State<'_, SharedState>) -> Result<ProxyStatus, String> {
    Ok(state.lock().await.status.clone())
}

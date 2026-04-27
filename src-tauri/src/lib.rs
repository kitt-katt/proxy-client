mod commands;
mod events;
mod tray;

use proxy_client_core::{
    config::load_app_config,
    singbox::manager::SingBoxManager,
    state::{new_shared_state, SharedManager},
};
use std::{path::PathBuf, sync::Arc};
use tauri::Manager;

/// Централизует разрешение пути к пользовательской директории данных.
pub struct AppContext;

impl AppContext {
    pub fn data_dir() -> PathBuf {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("proxy-client")
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "proxy_client=info,proxy_client_core=info".parse().unwrap()),
        )
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let data_dir = AppContext::data_dir();
            let config_path = data_dir.join("app.json");
            let app_config = load_app_config(&config_path).unwrap_or_default();
            let state = new_shared_state(app_config);

            let singbox_binary = app
                .path()
                .resource_dir()
                .unwrap_or_default()
                .join("sing-box");
            let singbox_config = data_dir.join("sing-box").join("config.json");
            let manager: SharedManager =
                Arc::new(SingBoxManager::new(singbox_binary, singbox_config));

            app.manage(state);
            app.manage(manager);

            tray::setup_tray(app.handle())?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::proxy::connect,
            commands::proxy::disconnect,
            commands::proxy::get_status,
            commands::config::get_config,
            commands::config::save_config,
            commands::rules::get_custom_direct,
            commands::rules::get_custom_proxy,
            commands::rules::add_direct_domain,
            commands::rules::add_proxy_domain,
            commands::rules::remove_direct_domain,
            commands::rules::remove_proxy_domain,
            commands::server::initialize,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
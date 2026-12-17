pub mod activity;
pub mod bridge;
pub mod catalog;
pub mod discovery;
pub mod launcher;
pub mod macos_discovery;
pub mod macos_launcher;
pub mod paths;
pub mod profiles;
pub mod sessions;
pub mod settings;
pub mod sidecar;
pub mod theme;
pub mod tray;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default();

    #[cfg(debug_assertions)]
    {
        // Dev-only MCP bridge for AI tooling (tauri-mcp). Unauthenticated WebSocket,
        // so bind localhost only.
        builder = builder.plugin(
            tauri_plugin_mcp_bridge::Builder::new().bind_address("127.0.0.1").build(),
        );
    }

    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(sessions::SessionManager::default())
        .setup(|app| {
            bridge::start_daemon_socket_server(app.handle().clone());
            if let Err(err) = tray::init_tray(app.handle()) {
                eprintln!("sandbox-it tray init warning: {err}");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            sidecar::check_env,
            theme::get_system_theme,
            profiles::list_categories,
            profiles::list_profiles,
            profiles::get_profile,
            profiles::create_profile_from_preset,
            profiles::save_profile,
            profiles::apply_preset_to_profile,
            profiles::delete_profile,
            discovery::discover_installed_apps,
            discovery::autocomplete_command,
            catalog::lookup_catalog_app,
            launcher::install_launcher,
            launcher::remove_launcher,
            sessions::launch_app,
            sessions::stop_app,
            sessions::restart_with_preset,
            sessions::restart_unprotected,
            sessions::list_sessions,
            sessions::list_activity,
            sessions::clear_activity,
            sessions::list_pending_asks,
            sessions::respond_to_ask,
            sessions::allow_blocked_domain,
            sessions::deny_blocked_domain,
            settings::get_app_settings,
            settings::set_app_settings,
        ])
        .build(tauri::generate_context!())
        .expect("error while building sandbox-it")
        .run(|app_handle, event| {
            if let tauri::RunEvent::Exit = event {
                app_handle
                    .state::<sessions::SessionManager>()
                    .stop_all_gui_sessions(app_handle);
            }
        });
}

pub mod activity;
pub mod bridge;
pub mod catalog;
pub mod discovery;
pub mod icons;
pub mod inference;
pub mod launcher;
pub mod macos_discovery;
pub mod macos_launcher;
pub mod paths;
pub mod proc_tree;
pub mod profiles;
pub mod sessions;
pub mod settings;
pub mod sidecar;
pub mod theme;
pub mod tray;

use tauri::Manager;

fn should_show_window(start_hidden: bool, tray_init_ok: bool) -> bool {
    !start_hidden || !tray_init_ok
}

#[cfg(test)]
mod tests {
    use super::should_show_window;

    #[test]
    fn test_should_show_window_truth_table() {
        assert!(should_show_window(false, true));
        assert!(should_show_window(false, false));
        assert!(should_show_window(true, false));
        assert!(!should_show_window(true, true));
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    #[allow(unused_mut)]
    let mut builder = tauri::Builder::default();

    #[cfg(all(debug_assertions, feature = "mcp-bridge"))]
    {
        // Dev-only MCP bridge for AI tooling (tauri-mcp). Unauthenticated WebSocket,
        // so bind localhost only.
        builder = builder.plugin(
            tauri_plugin_mcp_bridge::Builder::new().bind_address("127.0.0.1").build(),
        );
    }

    #[cfg(feature = "e2e-testing")]
    {
        // Control server for @srsholmes/tauri-playwright e2e tests. Only active
        // when the app is built with --features e2e-testing; listens on
        // /tmp/tauri-playwright.sock (the plugin ignores socket env overrides).
        builder = builder.plugin(tauri_plugin_playwright::init_with_config(
            tauri_plugin_playwright::PluginConfig::new(),
        ));
    }

    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(sessions::SessionManager::default())
        .setup(|app| {
            bridge::start_daemon_socket_server(app.handle().clone());
            let tray_result = tray::init_tray(app.handle());
            if let Err(err) = &tray_result {
                eprintln!("sandbox-it tray init warning: {err}");
            }
            let tray_ok = tray_result.is_ok();

            if let Some(window) = app.get_webview_window("main") {
                // Paint the native window in the theme's background while the
                // webview loads, so startup never flashes white. Detection is
                // fast on macOS and omarchy/KDE hosts; slower hosts simply keep
                // the default until the color lands.
                let bg_window = window.clone();
                tauri::async_runtime::spawn_blocking(move || {
                    let settings = settings::load_settings();
                    let theme = theme::detect_system_theme();
                    let _ = bg_window.set_background_color(Some(theme::initial_window_background(
                        &settings.theme_mode,
                        &theme,
                    )));
                });
                if should_show_window(settings::load_settings().start_hidden, tray_ok) {
                    let _ = window.show();
                }
                if tray_ok {
                    // Without a tray there is no way back from a hidden window.
                    let tray_window = window.clone();
                    window.on_window_event(move |event| {
                        if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                            if settings::load_settings().close_to_tray {
                                api.prevent_close();
                                let _ = tray_window.hide();
                            }
                        }
                    });
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            sidecar::check_env,
            theme::get_system_theme,
            inference::inference_probe_server,
            inference::inference_scan_ports,
            inference::inference_is_server_installed,
            profiles::list_categories,
            profiles::list_profiles,
            profiles::get_profile,
            profiles::create_profile_from_preset,
            profiles::save_profile,
            profiles::apply_preset_to_profile,
            profiles::apply_custom_preset_to_profile,
            profiles::delete_profile,
            profiles::list_custom_presets,
            profiles::save_custom_preset,
            profiles::promote_custom_preset,
            profiles::demote_custom_preset,
            profiles::delete_custom_preset,
            profiles::get_preset_baseline,
            discovery::discover_installed_apps,
            discovery::autocomplete_command,
            catalog::lookup_catalog_app,
            launcher::install_launcher,
            launcher::remove_launcher,
            sessions::launch_app,
            sessions::stop_app,
            sessions::restart_with_preset,
            sessions::restart_with_custom_preset,
            sessions::restart_unprotected,
            sessions::list_sessions,
            sessions::list_activity,
            sessions::clear_activity,
            sessions::list_pending_asks,
            sessions::respond_to_ask,
            sessions::allow_blocked_domain,
            sessions::deny_blocked_domain,
            sessions::check_launch_conflicts,
            sessions::stop_launch_conflicts,
            settings::get_app_settings,
            settings::set_app_settings,
            icons::get_app_icon,
        ])
        .build(tauri::generate_context!())
        .expect("error while building sandbox-it")
        .run(|app_handle, event| {
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Reopen {
                has_visible_windows: false,
                ..
            } = event
            {
                if let Some(window) = app_handle.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            if let tauri::RunEvent::Exit = event {
                let manager = app_handle.state::<sessions::SessionManager>();
                if !manager.keep_sessions_on_exit() {
                    manager.stop_all_gui_sessions(app_handle);
                }
            }
        });
}

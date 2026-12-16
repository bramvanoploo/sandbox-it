pub mod activity;
pub mod discovery;
pub mod launcher;
pub mod paths;
pub mod profiles;
pub mod sidecar;
pub mod theme;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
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
            launcher::install_launcher,
            launcher::remove_launcher,
        ])
        .run(tauri::generate_context!())
        .expect("error while running sandbox-it");
}

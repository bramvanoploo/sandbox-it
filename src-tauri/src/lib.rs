pub mod paths;
pub mod profiles;
pub mod sidecar;
pub mod theme;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            sidecar::check_env,
            theme::get_system_theme,
        ])
        .run(tauri::generate_context!())
        .expect("error while running sandbox-it");
}

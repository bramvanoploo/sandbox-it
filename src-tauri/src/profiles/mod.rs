pub mod custom_presets;
pub mod presets;
pub mod schema;
pub mod store;

use crate::sidecar::resolve_seccomp_path;
use custom_presets::{preset_baseline, CustomPreset, CustomPresetStore, SaveCustomPresetInput};
use presets::CategoryDefinition;
use schema::{AppCategory, AppProfile, AppType, SandboxRuntimeConfig};
use store::{CreateProfileInput, ProfileStore};

#[tauri::command]
pub fn list_categories() -> Vec<CategoryDefinition> {
    presets::list_categories()
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileList {
    pub profiles: Vec<AppProfile>,
    /// Files quarantined as `<name>.json.invalid` because they did not parse.
    pub warnings: Vec<String>,
}

#[tauri::command]
pub async fn list_profiles() -> Result<ProfileList, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let (profiles, warnings) = ProfileStore::from_default_paths()?.list_with_warnings()?;
        Ok(ProfileList { profiles, warnings })
    })
    .await
    .map_err(|err| format!("list_profiles worker panicked: {err}"))?
}

#[tauri::command]
pub async fn get_profile(id: String) -> Result<AppProfile, String> {
    tauri::async_runtime::spawn_blocking(move || ProfileStore::from_default_paths()?.get(&id))
        .await
        .map_err(|err| format!("get_profile worker panicked: {err}"))?
}

#[tauri::command]
pub async fn create_profile_from_preset(
    app: tauri::AppHandle,
    input: CreateProfileInput,
) -> Result<AppProfile, String> {
    let seccomp = resolve_seccomp_path(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let created =
            ProfileStore::from_default_paths()?.create_from_preset(input, seccomp.as_deref())?;
        crate::tray::sync_app_trays(&app);
        Ok(created)
    })
    .await
    .map_err(|err| format!("create_profile_from_preset worker panicked: {err}"))?
}

#[tauri::command]
pub async fn save_profile(
    app: tauri::AppHandle,
    mut profile: AppProfile,
) -> Result<AppProfile, String> {
    let seccomp = resolve_seccomp_path(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let saved = ProfileStore::from_default_paths()?.save(&mut profile, seccomp.as_deref())?;
        crate::tray::sync_app_trays(&app);
        Ok(saved)
    })
    .await
    .map_err(|err| format!("save_profile worker panicked: {err}"))?
}

#[tauri::command]
pub async fn apply_preset_to_profile(
    app: tauri::AppHandle,
    id: String,
    category: AppCategory,
    preset_id: String,
) -> Result<AppProfile, String> {
    let seccomp = resolve_seccomp_path(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let updated = ProfileStore::from_default_paths()?.apply_preset(
            &id,
            category,
            &preset_id,
            seccomp.as_deref(),
        )?;
        crate::tray::sync_app_trays(&app);
        Ok(updated)
    })
    .await
    .map_err(|err| format!("apply_preset_to_profile worker panicked: {err}"))?
}

#[tauri::command]
pub async fn apply_custom_preset_to_profile(
    app: tauri::AppHandle,
    id: String,
    preset_id: String,
) -> Result<AppProfile, String> {
    let seccomp = resolve_seccomp_path(&app);
    tauri::async_runtime::spawn_blocking(move || {
        let presets = CustomPresetStore::from_default_paths()?;
        let preset = presets.get(&preset_id)?;
        let updated = ProfileStore::from_default_paths()?
            .apply_custom_preset(&id, &preset, seccomp.as_deref())?;
        crate::tray::sync_app_trays(&app);
        Ok(updated)
    })
    .await
    .map_err(|err| format!("apply_custom_preset_to_profile worker panicked: {err}"))?
}

#[tauri::command]
pub async fn delete_profile(app: tauri::AppHandle, id: String) -> Result<(), String> {
    use tauri::Manager;

    tauri::async_runtime::spawn_blocking(move || {
        app.state::<crate::sessions::SessionManager>()
            .stop_session(&app, &id)?;
        let store = ProfileStore::from_default_paths()?;
        delete_profile_files(&store, &id, || {
            crate::launcher::remove_profile_launcher(&store, &id)
        })?;
        crate::tray::sync_app_trays(&app);
        Ok(())
    })
    .await
    .map_err(|err| format!("delete_profile worker panicked: {err}"))?
}

/// Remove the launcher first, then the profile: a failed launcher removal must
/// abort the delete, never orphan a launcher pointing at a missing profile.
fn delete_profile_files(
    store: &ProfileStore,
    id: &str,
    remove_launcher: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    remove_launcher()?;
    store.delete(id)
}

#[tauri::command]
pub async fn list_custom_presets() -> Result<Vec<CustomPreset>, String> {
    tauri::async_runtime::spawn_blocking(|| CustomPresetStore::from_default_paths()?.list())
        .await
        .map_err(|err| format!("list_custom_presets worker panicked: {err}"))?
}

#[tauri::command]
pub async fn save_custom_preset(input: SaveCustomPresetInput) -> Result<CustomPreset, String> {
    tauri::async_runtime::spawn_blocking(move || CustomPresetStore::from_default_paths()?.save(input))
        .await
        .map_err(|err| format!("save_custom_preset worker panicked: {err}"))?
}

#[tauri::command]
pub async fn promote_custom_preset(id: String) -> Result<CustomPreset, String> {
    tauri::async_runtime::spawn_blocking(move || CustomPresetStore::from_default_paths()?.promote(&id))
        .await
        .map_err(|err| format!("promote_custom_preset worker panicked: {err}"))?
}

#[tauri::command]
pub async fn demote_custom_preset(id: String, category_id: AppCategory) -> Result<CustomPreset, String> {
    tauri::async_runtime::spawn_blocking(move || {
        CustomPresetStore::from_default_paths()?.demote(&id, category_id)
    })
    .await
    .map_err(|err| format!("demote_custom_preset worker panicked: {err}"))?
}

#[tauri::command]
pub async fn delete_custom_preset(id: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || CustomPresetStore::from_default_paths()?.delete(&id))
        .await
        .map_err(|err| format!("delete_custom_preset worker panicked: {err}"))?
}

/// Baseline sandbox config for a built-in preset (same source as profile creation).
#[tauri::command]
pub fn get_preset_baseline(
    category: AppCategory,
    preset_id: String,
    app_type: AppType,
    working_dir: Option<String>,
) -> Result<SandboxRuntimeConfig, String> {
    preset_baseline(category, &preset_id, app_type, working_dir)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::schema::{AppCategory, AppType};
    use crate::profiles::store::CreateProfileInput;
    use std::path::Path;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempDirs {
        root: PathBuf,
    }

    impl TempDirs {
        fn new(tag: &str) -> TempDirs {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir().join(format!("sandbox-it-delprefix-{tag}-{unique}"));
            std::fs::create_dir_all(&root).unwrap();
            TempDirs { root }
        }

        fn store(&self) -> ProfileStore {
            ProfileStore::new(
                self.root.join("profiles"),
                self.root.join("runtime"),
            )
        }
    }

    impl Drop for TempDirs {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn mk_profile(store: &ProfileStore, name: &str) -> crate::profiles::schema::AppProfile {
        let input = CreateProfileInput {
            id: None,
            name: name.to_string(),
            app_type: AppType::Gui,
            category: AppCategory::AudioProduction,
            preset_id: "offline-studio".to_string(),
            icon: None,
            app_id: None,
            command: "/usr/bin/true".to_string(),
            parameters: vec![],
            working_dir: None,
            chromium_proxy_hint: false,
            extra_allow_write: vec![],
            extra_allowed_domains: vec![],
            extra_capabilities: None,
            own_data_dirs: vec![],
            use_host_app_data: false,
            inference_servers: None,
            custom_preset_id: None,
        };
        store.create_from_preset(input, None).unwrap()
    }

    #[test]
    fn test_delete_profile_files_aborts_on_launcher_removal_failure() {
        let tmp = TempDirs::new("abort");
        let store = tmp.store();
        let profile = mk_profile(&store, "Keep");

        let err = delete_profile_files(&store, &profile.id, || Err("launcher stuck".to_string()))
            .unwrap_err();
        assert!(err.contains("launcher stuck"), "got: {err}");
        assert!(
            store.get(&profile.id).is_ok(),
            "profile must survive a failed launcher removal"
        );

        delete_profile_files(&store, &profile.id, || Ok(())).unwrap();
        assert!(store.get(&profile.id).is_err(), "profile must be gone after success");
    }

    #[test]
    fn test_delete_profile_removes_installed_launcher_files() {
        let tmp = TempDirs::new("delete-launcher");
        let store = tmp.store();
        let profile = mk_profile(&store, "SandboxedApp");
        let apps_dir = tmp.root.join("applications");
        std::fs::create_dir_all(&apps_dir).unwrap();

        #[cfg(target_os = "macos")]
        crate::macos_launcher::install_macos_launcher_in_dir(
            &store,
            &profile.id,
            &apps_dir,
            Path::new("/usr/bin/true"),
            None,
        )
        .unwrap();
        #[cfg(not(target_os = "macos"))]
        crate::launcher::install_launcher_in_dir(
            &store,
            &profile.id,
            &apps_dir,
            Path::new("/usr/bin/true"),
            None,
        )
        .unwrap();

        let launcher_path = store
            .get(&profile.id)
            .unwrap()
            .launcher
            .path
            .clone()
            .unwrap();
        assert!(Path::new(&launcher_path).exists(), "launcher must be installed");

        // delete_profile equivalent: real launcher removal, then store delete.
        delete_profile_files(&store, &profile.id, || {
            #[cfg(target_os = "macos")]
            {
                crate::macos_launcher::remove_macos_launcher_in_dir(
                    &store,
                    &profile.id,
                    &apps_dir,
                    None,
                )?;
            }
            #[cfg(not(target_os = "macos"))]
            {
                crate::launcher::remove_launcher_in_dir(&store, &profile.id, &apps_dir, None)?;
            }
            Ok(())
        })
        .unwrap();

        assert!(
            !Path::new(&launcher_path).exists(),
            "launcher must be gone after delete"
        );
        assert!(store.get(&profile.id).is_err(), "profile must be gone");
    }
}

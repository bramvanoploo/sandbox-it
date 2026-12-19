use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use super::presets::build_preset_sandbox;
use super::schema::{
    slugify_profile_id, validate_profile_id, AppCategory, AppType, SandboxRuntimeConfig,
};
use super::store::atomic_write_json;
use crate::paths::config_dir;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PresetScope {
    App,
    Global,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomPreset {
    pub id: String,
    pub name: String,
    pub scope: PresetScope,
    pub app_id: Option<String>,
    pub config: SandboxRuntimeConfig,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveCustomPresetInput {
    /// Set to update an existing preset in place instead of creating a new one.
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    pub scope: PresetScope,
    #[serde(default)]
    pub app_id: Option<String>,
    pub config: SandboxRuntimeConfig,
}

#[derive(Debug, Clone)]
pub struct CustomPresetStore {
    pub dir: PathBuf,
}

impl CustomPresetStore {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn from_default_paths() -> Result<Self, String> {
        Ok(Self::new(config_dir()?.join("presets")))
    }

    fn path(&self, id: &str) -> PathBuf {
        self.dir.join(format!("{id}.json"))
    }

    pub fn list(&self) -> Result<Vec<CustomPreset>, String> {
        if !self.dir.exists() {
            return Ok(vec![]);
        }
        let mut out: Vec<CustomPreset> = vec![];
        for entry in fs::read_dir(&self.dir).map_err(|err| format!("Failed to read presets dir: {err}"))? {
            let path = entry.map_err(|err| format!("Failed to read presets dir: {err}"))?.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            let raw = fs::read_to_string(&path)
                .map_err(|err| format!("Failed to read {}: {err}", path.display()))?;
            out.push(
                serde_json::from_str(&raw)
                    .map_err(|err| format!("Invalid preset JSON in {}: {err}", path.display()))?,
            );
        }
        out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        Ok(out)
    }

    pub fn get(&self, id: &str) -> Result<CustomPreset, String> {
        // Trust boundary: ids arrive via IPC and must not escape the presets dir.
        validate_profile_id(id)?;
        let raw = fs::read_to_string(self.path(id))
            .map_err(|_| format!("Custom preset '{id}' not found"))?;
        serde_json::from_str(&raw).map_err(|err| format!("Invalid preset JSON for '{id}': {err}"))
    }

    pub fn save(&self, input: SaveCustomPresetInput) -> Result<CustomPreset, String> {
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err("Preset name cannot be empty".to_string());
        }
        let app_id = input
            .app_id
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        match (input.scope, &app_id) {
            (PresetScope::App, None) => return Err("App-scoped presets require an application".to_string()),
            (PresetScope::Global, Some(_)) => {
                return Err("Global presets cannot be bound to a single app".to_string())
            }
            _ => {}
        }
        for existing in self.list()? {
            if existing.name == name && input.id.as_deref() != Some(existing.id.as_str()) {
                return Err(format!("Preset \"{name}\" already exists"));
            }
        }
        let id = match input.id {
            Some(explicit) => self.get(&explicit)?.id,
            None => self.next_unique_id(&name),
        };
        let preset = CustomPreset {
            id: id.clone(),
            name,
            scope: input.scope,
            app_id,
            config: input.config,
        };
        atomic_write_json(&self.path(&id), &preset)?;
        Ok(preset)
    }

    pub fn promote(&self, id: &str) -> Result<CustomPreset, String> {
        let mut preset = self.get(id)?;
        preset.scope = PresetScope::Global;
        preset.app_id = None;
        atomic_write_json(&self.path(&preset.id), &preset)?;
        Ok(preset)
    }

    pub fn demote(&self, id: &str, app_id: &str) -> Result<CustomPreset, String> {
        let trimmed = app_id.trim();
        if trimmed.is_empty() {
            return Err("Target application is required".to_string());
        }
        let mut preset = self.get(id)?;
        preset.scope = PresetScope::App;
        preset.app_id = Some(trimmed.to_string());
        atomic_write_json(&self.path(&preset.id), &preset)?;
        Ok(preset)
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        validate_profile_id(id)?;
        fs::remove_file(self.path(id))
            .map_err(|err| format!("Failed to delete preset '{id}': {err}"))
    }

    fn next_unique_id(&self, name: &str) -> String {
        let base = slugify_profile_id(name);
        let mut candidate = base.clone();
        let mut suffix = 2;
        while self.path(&candidate).exists() {
            candidate = format!("{base}-{suffix}");
            suffix += 1;
        }
        candidate
    }
}

/// Baseline sandbox config for a built-in preset; same source as profile creation.
pub fn preset_baseline(
    category: AppCategory,
    preset_id: &str,
    app_type: AppType,
    working_dir: Option<String>,
) -> Result<SandboxRuntimeConfig, String> {
    build_preset_sandbox(category, preset_id, app_type, working_dir.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::presets::build_preset_sandbox;
    use crate::profiles::schema::{AppCategory, AppType, SandboxRuntimeConfig};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static SEQ: AtomicUsize = AtomicUsize::new(0);

    fn temp_store() -> CustomPresetStore {
        let dir = std::env::temp_dir().join(format!(
            "srt-presets-test-{}-{}",
            std::process::id(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        CustomPresetStore::new(dir)
    }

    fn sample_config() -> SandboxRuntimeConfig {
        build_preset_sandbox(AppCategory::WebBrowser, "safe-browsing", AppType::Gui, None)
            .expect("safe-browsing builds")
    }

    fn input(name: &str, scope: PresetScope, app_id: Option<&str>) -> SaveCustomPresetInput {
        SaveCustomPresetInput {
            id: None,
            name: name.to_string(),
            scope,
            app_id: app_id.map(|s| s.to_string()),
            config: sample_config(),
        }
    }

    #[test]
    fn save_rejects_duplicate_name() {
        let store = temp_store();
        store
            .save(input("My Preset", PresetScope::App, Some("chrome")))
            .expect("first save");
        let err = store
            .save(input("My Preset", PresetScope::Global, None))
            .expect_err("duplicate name must be rejected");
        assert!(err.to_lowercase().contains("already exists"), "unexpected error: {err}");
    }

    #[test]
    fn save_app_scope_requires_app_id() {
        let store = temp_store();
        let err = store
            .save(input("No App", PresetScope::App, None))
            .expect_err("app scope without appId must be rejected");
        assert!(!err.is_empty());
    }

    #[test]
    fn save_update_in_place_keeps_name() {
        let store = temp_store();
        let created = store
            .save(input("My Preset", PresetScope::Global, None))
            .expect("first save");
        let updated = store
            .save(SaveCustomPresetInput {
                id: Some(created.id.clone()),
                ..input("My Preset", PresetScope::Global, None)
            })
            .expect("update in place");
        assert_eq!(updated.id, created.id);
        assert_eq!(updated.name, "My Preset");
        assert_eq!(store.list().expect("list").len(), 1);
    }

    #[test]
    fn promote_clears_app_id() {
        let store = temp_store();
        let created = store
            .save(input("Scoped", PresetScope::App, Some("chrome")))
            .expect("save");
        let promoted = store.promote(&created.id).expect("promote");
        assert_eq!(promoted.scope, PresetScope::Global);
        assert_eq!(promoted.app_id, None);
    }

    #[test]
    fn demote_sets_scope_and_app() {
        let store = temp_store();
        let created = store
            .save(input("Global One", PresetScope::Global, None))
            .expect("save");
        let demoted = store.demote(&created.id, "chrome").expect("demote");
        assert_eq!(demoted.scope, PresetScope::App);
        assert_eq!(demoted.app_id.as_deref(), Some("chrome"));
    }

    #[test]
    fn delete_removes_file() {
        let store = temp_store();
        let created = store
            .save(input("Gone", PresetScope::Global, None))
            .expect("save");
        store.delete(&created.id).expect("delete");
        assert!(store.list().expect("list").is_empty());
        assert!(!store.dir.join(format!("{}.json", created.id)).exists());
    }

    #[test]
    fn invalid_ids_cannot_escape_the_presets_dir() {
        let store = temp_store();
        let long = "a".repeat(65);
        let bad_ids = ["../evil", "a/b", "/abs", "Upper", "", "x.y", long.as_str()];
        for bad in bad_ids {
            assert!(store.get(bad).is_err(), "get({bad}) must be rejected");
            assert!(store.delete(bad).is_err(), "delete({bad}) must be rejected");
            assert!(
                store
                    .save(SaveCustomPresetInput {
                        id: Some(bad.to_string()),
                        ..input("X", PresetScope::Global, None)
                    })
                    .is_err(),
                "save with id {bad} must be rejected"
            );
        }
    }

    #[test]
    fn baseline_matches_build_preset_sandbox() {
        let baseline = preset_baseline(AppCategory::WebBrowser, "safe-browsing", AppType::Gui, None)
            .expect("baseline");
        assert_eq!(
            baseline,
            build_preset_sandbox(AppCategory::WebBrowser, "safe-browsing", AppType::Gui, None)
                .expect("preset sandbox")
        );
    }
}
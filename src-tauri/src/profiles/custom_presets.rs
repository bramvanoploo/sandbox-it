use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use super::presets::build_preset_sandbox;
use super::schema::{
    validate_profile_id, AppCategory, AppType, SandboxRuntimeConfig,
};
use super::store::{atomic_write_json, next_unique_id_in};
use crate::paths::config_dir;
use std::sync::Mutex;

// Serializes preset writes so concurrent saves cannot interleave or race
// the duplicate-name check (mirrors ProfileStore::SAVE_LOCK).
static PRESET_SAVE_LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PresetScope {
    Category,
    Global,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CustomPreset {
    pub id: String,
    pub name: String,
    pub scope: PresetScope,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category_id: Option<AppCategory>,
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
    pub category_id: Option<AppCategory>,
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
            let raw = match fs::read_to_string(&path) {
                Ok(raw) => raw,
                Err(err) => {
                    eprintln!("sandbox-it: skipping unreadable preset {}: {err}", path.display());
                    continue;
                }
            };
            match serde_json::from_str(&raw) {
                Ok(preset) => out.push(preset),
                Err(err) => {
                    eprintln!("sandbox-it: skipping invalid preset {}: {err}", path.display());
                }
            }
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
        let _guard = PRESET_SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err("Preset name cannot be empty".to_string());
        }
        match (input.scope, &input.category_id) {
            (PresetScope::Category, None) => {
                return Err("Category-scoped presets require a category".to_string())
            }
            (PresetScope::Global, Some(_)) => {
                return Err("Global presets cannot be bound to a single category".to_string())
            }
            _ => {}
        }
        for existing in self.list()? {
            if existing.name == name && input.id.as_deref() != Some(existing.id.as_str()) {
                return Err(format!("Preset \"{name}\" already exists"));
            }
        }
        let id = match input.id {
            // Use the requested ID itself (validated), never the ID stored
            // inside the file: a hand-edited file whose internal ID differs
            // from its filename would otherwise write over another preset.
            Some(explicit) => {
                validate_profile_id(&explicit)?;
                // An explicit id means "update this preset": an unknown one is
                // stale UI, not licence to create a new preset.
                self.get(&explicit)?;
                explicit
            }
            None => self.next_unique_id(&name),
        };
        let preset = CustomPreset {
            id: id.clone(),
            name,
            scope: input.scope,
            category_id: input.category_id,
            config: input.config,
        };
        atomic_write_json(&self.path(&id), &preset)?;
        Ok(preset)
    }

    pub fn promote(&self, id: &str) -> Result<CustomPreset, String> {
        let _guard = PRESET_SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut preset = self.get(id)?;
        preset.scope = PresetScope::Global;
        preset.category_id = None;
        atomic_write_json(&self.path(&preset.id), &preset)?;
        Ok(preset)
    }

    pub fn demote(&self, id: &str, category_id: AppCategory) -> Result<CustomPreset, String> {
        let _guard = PRESET_SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut preset = self.get(id)?;
        preset.scope = PresetScope::Category;
        preset.category_id = Some(category_id);
        atomic_write_json(&self.path(&preset.id), &preset)?;
        Ok(preset)
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        let _guard = PRESET_SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        validate_profile_id(id)?;
        fs::remove_file(self.path(id))
            .map_err(|err| format!("Failed to delete preset '{id}': {err}"))
    }

    fn next_unique_id(&self, name: &str) -> String {
        next_unique_id_in(&self.dir, name)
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

    fn input(name: &str, scope: PresetScope, category_id: Option<AppCategory>) -> SaveCustomPresetInput {
        SaveCustomPresetInput {
            id: None,
            name: name.to_string(),
            scope,
            category_id,
            config: sample_config(),
        }
    }

    #[test]
    fn save_rejects_duplicate_name() {
        let store = temp_store();
        store
            .save(input("My Preset", PresetScope::Category, Some(AppCategory::WebBrowser)))
            .expect("first save");
        let err = store
            .save(input("My Preset", PresetScope::Global, None))
            .expect_err("duplicate name must be rejected");
        assert!(err.to_lowercase().contains("already exists"), "unexpected error: {err}");
    }

    #[test]
    fn save_enforces_scope_category_rules() {
        let store = temp_store();
        assert!(
            store
                .save(input("No Category", PresetScope::Category, None))
                .is_err(),
            "category scope without a category must be rejected"
        );
        assert!(
            store
                .save(input("Bound Global", PresetScope::Global, Some(AppCategory::WebBrowser)))
                .is_err(),
            "global scope with a category must be rejected"
        );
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
    fn save_with_unknown_explicit_id_is_rejected() {
        let store = temp_store();
        assert!(
            store
                .save(SaveCustomPresetInput {
                    id: Some("no-such-preset".to_string()),
                    ..input("Ghost", PresetScope::Global, None)
                })
                .is_err(),
            "an explicit id that does not exist must be rejected, not create a new preset"
        );
        assert!(store.list().expect("list").is_empty());
    }

    #[test]
    fn promote_clears_category() {
        let store = temp_store();
        let created = store
            .save(input("Scoped", PresetScope::Category, Some(AppCategory::WebBrowser)))
            .expect("save");
        let promoted = store.promote(&created.id).expect("promote");
        assert_eq!(promoted.scope, PresetScope::Global);
        assert_eq!(promoted.category_id, None);
    }

    #[test]
    fn demote_sets_scope_and_category() {
        let store = temp_store();
        let created = store
            .save(input("Global One", PresetScope::Global, None))
            .expect("save");
        let demoted = store.demote(&created.id, AppCategory::WebBrowser).expect("demote");
        assert_eq!(demoted.scope, PresetScope::Category);
        assert_eq!(demoted.category_id, Some(AppCategory::WebBrowser));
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
    fn list_skips_corrupt_preset_json() {
        let store = temp_store();
        store
            .save(input("Valid Preset", PresetScope::Global, None))
            .expect("save valid preset");
        fs::write(store.dir.join("broken.json"), b"{not json").unwrap();

        let listed = store.list().expect("list should skip corrupt preset");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].name, "Valid Preset");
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
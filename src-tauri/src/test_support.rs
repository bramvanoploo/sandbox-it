//! Shared `#[cfg(test)]` scaffolding: one temp-dir harness and one baseline
//! profile input, so a new `CreateProfileInput` field or temp-dir convention
//! edits one place instead of five modules.

use crate::profiles::schema::{AppCategory, AppType};
use crate::profiles::store::{CreateProfileInput, ProfileStore};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Temp root removed on drop (even when a test panics mid-assertion).
pub struct TempDir {
    pub root: PathBuf,
}

impl TempDir {
    pub fn new(tag: &str) -> TempDir {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("sandbox-it-test-{tag}-{unique}"));
        std::fs::create_dir_all(&root).unwrap();
        TempDir { root }
    }

    pub fn store(&self) -> ProfileStore {
        ProfileStore::new(self.root.join("profiles"), self.root.join("runtime"))
    }

    pub fn apps_dir(&self) -> PathBuf {
        self.root.join("applications")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// Baseline sample profile input; callers override the fields they care about.
pub fn profile_input(name: &str) -> CreateProfileInput {
    CreateProfileInput {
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
    }
}

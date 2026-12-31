use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

// Pid alone collides when two threads of one process write the same profile at once.
static TMP_SEQ: AtomicU64 = AtomicU64::new(0);
// Serializes profile saves: two tabs saving whole-profile clones at once
// must not interleave, or one edit silently overwrites the other.
static SAVE_LOCK: Mutex<()> = Mutex::new(());
static PROFILES_CACHE: OnceLock<Mutex<Option<Vec<AppProfile>>>> = OnceLock::new();

pub fn cached_profiles() -> Vec<AppProfile> {
    let cache = PROFILES_CACHE.get_or_init(|| Mutex::new(None));
    if let Some(hit) = cache.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        return hit.clone();
    }
    // Cache only a successful load: caching an error as an empty list would
    // leave the tray empty until the next save.
    match ProfileStore::from_default_paths().and_then(|s| s.list()) {
        Ok(loaded) => {
            *cache.lock().unwrap_or_else(|e| e.into_inner()) = Some(loaded.clone());
            loaded
        }
        Err(_) => Vec::new(),
    }
}

pub fn invalidate_profiles_cache() {
    if let Some(cache) = PROFILES_CACHE.get() {
        *cache.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

use super::custom_presets::{CustomPreset, CustomPresetStore, PresetScope};
use super::presets::build_preset_sandbox;
use super::schema::{
    entry_path, literal_if_glob, slugify_profile_id, sync_profile_invariants, validate_profile_id,
    AppCategory, AppProfile, AppTarget, AppType, CommandParameter, InferenceServerEntry,
    LauncherState, SeccompConfig,
};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProfileInput {
    #[serde(default)]
    pub id: Option<String>,
    pub name: String,
    pub app_type: AppType,
    pub category: AppCategory,
    pub preset_id: String,
    #[serde(default)]
    pub icon: Option<String>,
    /// App identity (catalog id or discovered app id) for one-profile-per-app enforcement.
    #[serde(default)]
    pub app_id: Option<String>,
    pub command: String,
    #[serde(default)]
    pub parameters: Vec<CommandParameter>,
    #[serde(default)]
    pub working_dir: Option<String>,
    #[serde(default)]
    pub chromium_proxy_hint: bool,
    /// Catalog deltas merged on top of the preset config (see docs/CATALOG_HANDOFF.md §5).
    #[serde(default)]
    pub extra_allow_write: Vec<String>,
    #[serde(default)]
    pub extra_allowed_domains: Vec<String>,
    #[serde(default)]
    pub extra_capabilities: Option<super::schema::CapabilitiesConfig>,
    /// App's own data/config dirs; seeded into allowWrite at creation and
    /// re-merged on every preset apply, recorded for protection.
    #[serde(default)]
    pub own_data_dirs: Vec<String>,
    /// Skip the per-profile XDG app-data redirect: the app uses its host data
    /// dirs as-is (e.g. pi-gui keeping its real ~/.pi config).
    #[serde(default)]
    pub use_host_app_data: bool,
    /// Inference server selection (ai-agent); rules are merged into allowedDomains.
    #[serde(default)]
    pub inference_servers: Option<Vec<InferenceServerEntry>>,
    /// Custom preset to base the sandbox config on (skips build_preset_sandbox + deltas).
    #[serde(default)]
    pub custom_preset_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ProfileStore {
    pub profiles_dir: PathBuf,
    pub runtime_dir: PathBuf,
    pub custom_presets: Option<CustomPresetStore>,
}

pub(crate) fn atomic_write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("Failed to create directory {}: {err}", parent.display()))?;
    }

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_name = format!(
        "{}.tmp.{}.{}.{}",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("profile"),
        std::process::id(),
        nanos,
        TMP_SEQ.fetch_add(1, Ordering::Relaxed)
    );
    let tmp_path = path.with_file_name(tmp_name);

    let bytes = serde_json::to_vec_pretty(value)
        .map_err(|err| format!("Failed to serialize {}: {err}", path.display()))?;

    if let Err(err) = fs::write(&tmp_path, bytes) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed to write {}: {err}", tmp_path.display()));
    }

    #[cfg(unix)]
    {
        // Durability: the bytes must be on disk before the rename makes them
        // the profile, and the directory entry must be durable after it.
        let file = fs::File::open(&tmp_path).map_err(|err| {
            let _ = fs::remove_file(&tmp_path);
            format!("Failed to open {}: {err}", tmp_path.display())
        })?;
        file.sync_data().map_err(|err| {
            let _ = fs::remove_file(&tmp_path);
            format!("Failed to sync {}: {err}", tmp_path.display())
        })?;
    }

    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("Failed to finalize {}: {err}", path.display()));
    }

    #[cfg(unix)]
    {
        if let Some(parent) = path.parent() {
            // Best effort: a failed dir sync does not lose the profile.
            if let Ok(dir) = fs::File::open(parent) {
                let _ = dir.sync_all();
            }
        }
    }

    Ok(())
}

/// Hostnames, IPv4 and IPv6 only; blocks scheme/path/space input.
/// A colon is only valid as part of an IPv6 literal — "localhost:8000" would
/// build a double-port rule.
fn valid_inference_host(host: &str) -> bool {
    !host.is_empty()
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == ':')
        && (!host.contains(':') || host.parse::<std::net::Ipv6Addr>().is_ok())
}

/// Identity token of a command: the Flatpak app id for `flatpak run <id>`,
/// else the lowercased basename of the executable (preserving spaces inside
/// macOS `.app` bundle paths and stripping trailing CLI flags).
pub(crate) fn command_identity(cmd: &str) -> String {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let mut tokens = trimmed.split_whitespace();
    let wrapper = tokens.next().unwrap_or("").trim_end_matches('/');
    let wrapper_name = wrapper.rsplit('/').next().unwrap_or(wrapper).to_lowercase();
    if wrapper_name == "flatpak" && tokens.next() == Some("run") {
        // Skip flatpak flags (--user, --branch, …) to reach the app id.
        return tokens.find(|t| !t.starts_with('-')).unwrap_or("").to_string();
    }

    let exe = if let Some(idx) = trimmed.find(".app/").or_else(|| {
        if trimmed.ends_with(".app") {
            Some(trimmed.len() - 4)
        } else {
            None
        }
    }) {
        let after = idx + 4;
        let exe_end = trimmed[after..]
            .find(" -")
            .map(|rel| after + rel)
            .unwrap_or(trimmed.len());
        trimmed[..exe_end].trim_end_matches('/')
    } else if trimmed.starts_with('/') && !trimmed.contains(" -") && Path::new(trimmed).exists() {
        trimmed.trim_end_matches('/')
    } else {
        wrapper
    };
    exe.rsplit('/').next().unwrap_or(exe).to_lowercase()
}

/// The command as a single executable path, or None when it is a bare name
/// (PATH-resolved) or carries wrapper arguments that make a path comparison
/// meaningless. macOS bundle executables keep their full path even with
/// trailing flags — the path itself may contain spaces
/// ("…/MacOS/Google Chrome --incognito"); only the flags separate it.
fn plain_path_command(cmd: &str) -> Option<&str> {
    let trimmed = cmd.trim();
    if trimmed.is_empty() {
        return None;
    }
    if !trimmed.contains(char::is_whitespace) {
        return if trimmed.starts_with('/')
            || trimmed.starts_with("./")
            || trimmed.starts_with("~/")
        {
            Some(trimmed)
        } else {
            None
        };
    }
    let idx = trimmed.find(".app/")?;
    let after = idx + 4;
    let exe_end = trimmed[after..]
        .find(" -")
        .map(|rel| after + rel)
        .unwrap_or(trimmed.len());
    let exe = trimmed[..exe_end].trim_end_matches('/');
    if exe.starts_with('/') || exe.starts_with("./") || exe.starts_with("~/") {
        Some(exe)
    } else {
        None
    }
}

/// Expand `~` and canonicalize a command path for duplicate comparison;
/// falls back to the raw string when the path does not exist yet.
fn canonical_command_path(cmd: &str) -> String {
    let expanded = match cmd.strip_prefix("~/") {
        Some(rest) => match dirs::home_dir() {
            Some(home) => home.join(rest).to_string_lossy().into_owned(),
            None => cmd.to_string(),
        },
        None => cmd.to_string(),
    };
    fs::canonicalize(&expanded)
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or(expanded)
}

/// The name tokens that identify an app: its trimmed profile name and the
/// lowercased binary identity, empties dropped. Shared by own-dir derivation and
/// denial-driven auto-allow so the two never disagree on what the app is called.
pub(crate) fn identity_names(name: &str, command: &str) -> Vec<String> {
    [name.trim().to_string(), command_identity(command)]
        .into_iter()
        .filter(|n| !n.is_empty())
        .collect()
}

fn preset_applies_to(preset: &CustomPreset, category: AppCategory) -> bool {
    match preset.scope {
        PresetScope::Global => true,
        PresetScope::Category => preset.category_id == Some(category),
    }
}

/// Home directories no app may claim as its own, however its name is spelled.
pub(crate) const SENSITIVE_HOME_NAMES: &[&str] = &[
    "ssh",
    "aws",
    "gnupg",
    "kube",
    "config",
    "local",
    "var",
    "cache",
];

/// The app's identity dirs (own_data_dirs) are preset-independent: re-merge them
/// into a freshly built sandbox's allowWrite so preset switches don't strip them.
fn merge_own_data_dirs(sandbox: &mut super::schema::SandboxRuntimeConfig, dirs: &[String]) {
    for dir in dirs {
        let trimmed = dir.trim();
        if !trimmed.is_empty()
            && !sandbox
                .filesystem
                .allow_write
                .iter()
                .any(|e| entry_path(e) == trimmed)
        {
            sandbox.filesystem.allow_write.push(literal_if_glob(trimmed));
        }
    }
}

// The identity layer wins over preset denies: drop deny entries that exactly
// cover an own dir, so the re-merged allow actually takes effect (deny beats
// allow at launch on both platforms).
// shortcut: only exact matches are dropped; ancestor globs stay and the Files
// tab's ownFileConflict guard surfaces those instead.
fn strip_deny_covering_own_dirs(
    sandbox: &mut super::schema::SandboxRuntimeConfig,
    forms: &[&[String]],
) {
    for list in [&mut sandbox.filesystem.deny_read, &mut sandbox.filesystem.deny_write] {
        list.retain(|e| {
            let p = entry_path(e);
            !forms.iter().any(|f| f.iter().any(|d| d == p))
        });
    }
}

/// Existence-checked own-data dirs derived from the app's identity: XDG
/// config/data dirs named after the app (or its flatpak id) that already exist
/// on the host. Candidates that don't exist are dropped, so derivation never
/// grants write access to a dir that isn't there.
fn derive_own_data_dirs(name: &str, command: &str, app_id: Option<&str>, home: &Path) -> Vec<String> {
    let exact_name = name.trim();
    let identity = command_identity(command);
    let mut out: Vec<String> = vec![];
    // XDG forms: exact profile name and the lowercased binary identity. A dotted
    // identity is a flatpak/bundle id (handled below), not a dir name.
    // shortcut: candidates match case-sensitively; mixed-case dirs like
    // ~/.config/Code depend on the catalog's own_data_dirs. Upgrade to a
    // case-insensitive scan of existing entries if users report misses.
    for n in identity_names(name, command) {
        if n.is_empty() || n.contains('.') || !is_safe_path_component(&n) {
            continue;
        }
        // A name colliding with a well-known home dir must never win it back.
        if SENSITIVE_HOME_NAMES.iter().any(|s| s.eq_ignore_ascii_case(&n)) {
            continue;
        }
        for rel in [
            format!(".{n}"),
            format!(".config/{n}"),
            format!(".local/share/{n}"),
        ] {
            push_existing_home_dir(&mut out, &rel, home);
        }
    }
    // Flatpak/bundle ids: ~/.var/app/<id>.
    for id in [identity, app_id.map(str::trim).unwrap_or("").to_string()] {
        if id.contains('.')
            && !id.starts_with('.')
            && !id.ends_with('.')
            && !id.contains("..")
            && is_safe_path_component(&id)
        {
            push_existing_home_dir(&mut out, &format!(".var/app/{id}"), home);
        }
    }
    // macOS: ~/Library forms (Application Support/Caches/Preferences, vendor nesting).
    for rel in macos_gui_app_data_paths(command, exact_name, app_id) {
        if let Some(rel) = rel.strip_prefix("~/") {
            push_existing_home_dir(&mut out, rel, home);
        }
    }
    out
}

/// Upgrade path: profiles saved before ownDataDirs existed get their identity
/// layer derived now (existence-checked, same rules as at creation), so a
/// preset switch doesn't silently drop their data-dir grants.
fn backfill_own_data_dirs(profile: &mut AppProfile) {
    let Some(home) = dirs::home_dir() else {
        return;
    };
    for dir in derive_own_data_dirs(&profile.name, &profile.target.command, profile.app_id.as_deref(), &home) {
        if profile.own_data_dirs.iter().any(|d| d == &dir) {
            continue;
        }
        let resolved = crate::sessions::expand_tilde_working_dir(Some(&dir), Some(&home))
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| dir.clone());
        profile.own_data_dirs.push(dir);
        profile.own_data_dirs_resolved.push(resolved);
    }
}

fn push_existing_home_dir(out: &mut Vec<String>, rel: &str, home: &Path) {
    if home.join(rel).is_dir() {
        let display = format!("~/{}", rel);
        if !out.contains(&display) {
            out.push(display);
        }
    }
}

fn is_safe_path_component(s: &str) -> bool {
    !s.is_empty()
        && s != "."
        && s != ".."
        && !s.contains('/')
        && !s.contains('\\')
        && !s.contains('\0')
}

// macOS data-dir forms under ~/Library. Pure string logic; on Linux the
// existence check in derivation simply never matches.
fn macos_gui_app_data_paths(command: &str, name: &str, app_id: Option<&str>) -> Vec<String> {
    let mut paths = Vec::new();
    let stem = command
        .split(".app/")
        .next()
        .filter(|prefix| prefix.len() < command.len())
        .and_then(|prefix| Path::new(prefix).file_name())
        .and_then(|n| n.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| name.trim());

    if is_safe_path_component(stem) {
        paths.push(format!("~/Library/Application Support/{stem}"));
        paths.push(format!("~/Library/Caches/{stem}"));
        // Chrome-style vendor nesting: "Google Chrome" keeps its profile under
        // "Google/Chrome", not the flat stem. Grant both forms so the real
        // profile directory is writable.
        let mut words = stem.split_whitespace();
        let vendor = words.next().unwrap_or("");
        let product: String = words.collect::<Vec<_>>().join(" ");
        if !product.is_empty() && is_safe_path_component(vendor) && is_safe_path_component(&product)
        {
            paths.push(format!("~/Library/Application Support/{vendor}/{product}"));
            paths.push(format!("~/Library/Caches/{vendor}/{product}"));
        }
    }

    if let Some(bid) = app_id
        .map(str::trim)
        .filter(|s| s.contains('.') && is_safe_path_component(s))
    {
        paths.push(format!("~/Library/Application Support/{bid}"));
        paths.push(format!("~/Library/Caches/{bid}"));
        paths.push(format!("~/Library/Preferences/{bid}.plist"));
    }

    paths
}

fn valid_mach_service(name: &str) -> bool {
    if name.is_empty() || name.chars().any(char::is_whitespace) {
        return false;
    }
    let valid_char = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-');
    match name.find('*') {
        None => name.chars().all(valid_char),
        Some(idx) => idx > 0 && idx == name.len() - 1 && name[..idx].chars().all(valid_char),
    }
}

pub fn ensure_runtime_app_data_allow_write(
    profile: &AppProfile,
    runtime_cfg: &mut super::schema::SandboxRuntimeConfig,
) {
    if runtime_cfg.filesystem.disabled == Some(true) {
        return;
    }

    if crate::paths::uses_xdg_app_data(profile.app_type) {
        if profile.use_host_app_data {
            return;
        }
        if let Ok(app_data) = crate::paths::app_data_dir(&profile.id) {
            let path_str = app_data.to_string_lossy().into_owned();
            if !runtime_cfg
                .filesystem
                .allow_write
                .iter()
                .any(|p| entry_path(p) == &path_str)
            {
                runtime_cfg.filesystem.allow_write.push(path_str.into());
            }
        }
        return;
    }

    #[cfg(target_os = "macos")]
    if matches!(profile.app_type, AppType::Gui) {
        for path_str in macos_gui_app_data_paths(
            &profile.target.command,
            &profile.name,
            profile.app_id.as_deref(),
        ) {
            if !runtime_cfg
                .filesystem
                .allow_write
                .iter()
                .any(|p| entry_path(p) == &path_str)
            {
                runtime_cfg.filesystem.allow_write.push(path_str.into());
            }
        }
        // Chromium browsers create the ProcessSingleton socket in the per-user
        // Darwin temp dir (NSTemporaryDirectory ignores the TMPDIR override the
        // runtime sets for the child); without write access Chrome aborts with
        // "Failed to create socket directory".
        let tmp = std::env::temp_dir()
            .to_string_lossy()
            .trim_end_matches('/')
            .to_owned();
        if !tmp.is_empty()
            && !runtime_cfg
                .filesystem
                .allow_write
                .iter()
                .any(|p| entry_path(p) == &tmp)
        {
            runtime_cfg.filesystem.allow_write.push(tmp.into());
        }
    }
}

/// Build the resolved runtime config written to `<id>.sandbox.json` and sent
/// over `--control-fd` during live updates so both paths stay in lockstep.
pub fn runtime_config_for(
    profile: &AppProfile,
    seccomp_apply_path: Option<&Path>,
) -> super::schema::SandboxRuntimeConfig {
    let mut runtime_cfg = profile.sandbox.clone();
    ensure_runtime_app_data_allow_write(profile, &mut runtime_cfg);
    // Chromium sends unauthenticated proxy requests; the runtime blocks
    // plain HTTP otherwise (407/403). Only for the runtime config, never
    // the stored profile.
    if profile.target.chromium_proxy_hint && runtime_cfg.network.disabled != Some(true) {
        runtime_cfg.network.allow_unauthenticated_http_proxy = Some(true);
    }
    if runtime_cfg
        .telemetry
        .as_ref()
        .and_then(|t| t.filesystem)
        != Some(false)
    {
        // Omit redundant default telemetry block so older runtimes with strict
        // config schemas still accept default-enabled profiles.
        runtime_cfg.telemetry = None;
    }
    if let Some(seccomp_path) = seccomp_apply_path {
        let has_custom = runtime_cfg
            .seccomp
            .as_ref()
            .and_then(|s| s.apply_path.as_ref())
            .is_some();
        if !has_custom {
            runtime_cfg.seccomp = Some(SeccompConfig {
                apply_path: Some(seccomp_path.to_string_lossy().into_owned()),
            });
        }
    }
    runtime_cfg
}

/// First free `<slug>[-n].json` name in `dir` (shared by profiles and custom presets).
pub(crate) fn next_unique_id_in(dir: &Path, base_name: &str) -> String {
    let base = slugify_profile_id(base_name);
    if !dir.join(format!("{base}.json")).exists() {
        return base;
    }
    let mut n = 2usize;
    loop {
        let suffix = format!("-{n}");
        let max_base = 64usize.saturating_sub(suffix.len());
        let prefix: String = base.chars().take(max_base).collect();
        let candidate = format!("{}{suffix}", prefix.trim_end_matches('-'));
        if !dir.join(format!("{candidate}.json")).exists() {
            return candidate;
        }
        n += 1;
    }
}

impl ProfileStore {
    pub fn new(profiles_dir: PathBuf, runtime_dir: PathBuf) -> Self {
        Self {
            profiles_dir,
            runtime_dir,
            custom_presets: None,
        }
    }

    pub fn from_default_paths() -> Result<Self, String> {
        Ok(Self {
            profiles_dir: crate::paths::profiles_dir()?,
            runtime_dir: crate::paths::runtime_configs_dir()?,
            custom_presets: Some(CustomPresetStore::from_default_paths()?),
        })
    }

    fn profile_path(&self, id: &str) -> Result<PathBuf, String> {
        validate_profile_id(id)?;
        Ok(self.profiles_dir.join(format!("{id}.json")))
    }

    fn runtime_path(&self, id: &str) -> Result<PathBuf, String> {
        validate_profile_id(id)?;
        Ok(self.runtime_dir.join(format!("{id}.sandbox.json")))
    }

    fn next_unique_id(&self, base_name: &str) -> String {
        next_unique_id_in(&self.profiles_dir, base_name)
    }

    pub fn list(&self) -> Result<Vec<AppProfile>, String> {
        Ok(self.list_with_warnings()?.0)
    }

    pub fn list_with_warnings(&self) -> Result<(Vec<AppProfile>, Vec<String>), String> {
        let entries = match fs::read_dir(&self.profiles_dir) {
            Ok(rd) => rd,
            Err(err) if err.kind() == ErrorKind::NotFound => return Ok((vec![], vec![])),
            Err(err) => {
                return Err(format!(
                    "Failed to read profiles directory {}: {err}",
                    self.profiles_dir.display()
                ))
            }
        };

        let mut profiles = Vec::new();
        let mut warnings = Vec::new();
        // Quarantine a bad file instead of silently dropping it on every list:
        // the data stays recoverable as `<name>.json.invalid` and the user
        // gets a warning instead of a profile that "disappeared". A second
        // corruption of the same name gets `.invalid.1`, `.invalid.2`, … so no
        // backup is ever overwritten.
        let quarantine = |path: &Path, err: &str, warnings: &mut Vec<String>| {
            let mut invalid = path.as_os_str().to_os_string();
            invalid.push(".invalid");
            let mut candidate = PathBuf::from(&invalid);
            for n in 1.. {
                if !candidate.exists() {
                    break;
                }
                let mut name = path.as_os_str().to_os_string();
                name.push(format!(".invalid.{n}"));
                candidate = PathBuf::from(name);
            }
            match fs::rename(path, &candidate) {
                Ok(()) => warnings.push(format!(
                    "Skipping invalid profile file {}: {err}",
                    path.display()
                )),
                Err(rename_err) => warnings.push(format!(
                    "Invalid profile file {}: {err} (could not quarantine as {}: {rename_err}); it stays in place and will be skipped again on the next load",
                    path.display(),
                    candidate.display()
                )),
            }
        };
        for entry in entries {
            let entry =
                entry.map_err(|err| format!("Failed reading profile directory entry: {err}"))?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }

            let raw = match fs::read_to_string(&path) {
                Ok(raw) => raw,
                Err(err) => {
                    quarantine(&path, &err.to_string(), &mut warnings);
                    continue;
                }
            };
            let profile: AppProfile = match serde_json::from_str(&raw) {
                Ok(profile) => profile,
                Err(err) => {
                    quarantine(&path, &err.to_string(), &mut warnings);
                    continue;
                }
            };
            profiles.push(profile);
        }

        profiles.sort_by(|a, b| {
            a.name
                .to_lowercase()
                .cmp(&b.name.to_lowercase())
                .then_with(|| a.id.cmp(&b.id))
        });

        Ok((profiles, warnings))
    }

    pub fn get(&self, id: &str) -> Result<AppProfile, String> {
        let path = self.profile_path(id)?;
        let raw = fs::read_to_string(&path).map_err(|err| {
            if err.kind() == ErrorKind::NotFound {
                format!("Profile '{id}' not found")
            } else {
                format!("Failed reading profile '{id}': {err}")
            }
        })?;
        serde_json::from_str(&raw)
            .map_err(|err| format!("Invalid profile JSON in {}: {err}", path.display()))
    }

    fn validate_profile_before_save(&self, profile: &AppProfile) -> Result<PathBuf, String> {
        let profile_path = self.profile_path(&profile.id)?;
        if profile.category != AppCategory::AiAgent && profile.inference_servers.is_some() {
            return Err("Inference servers are only valid for ai-agent profiles".to_string());
        }
        if let Some(entries) = &profile.inference_servers {
            for entry in entries {
                if entry.server_id.trim().is_empty()
                    || entry.port == 0
                    || !valid_inference_host(&entry.host)
                {
                    return Err("Invalid inference server entry".to_string());
                }
            }
        }
        if let Some(services) = &profile.sandbox.network.allow_mach_lookup {
            for svc in services {
                if !valid_mach_service(svc) {
                    return Err(format!(
                        "Invalid allowMachLookup entry '{svc}': only letters, digits, '.', '_', '-' and at most one trailing '*' are allowed"
                    ));
                }
            }
        }
        for backend in &profile.backends {
            if backend.name.trim().is_empty()
                || backend.name.chars().any(|c| c.is_control())
                || backend.command.is_empty()
                || backend.command.iter().any(|arg| arg.trim().is_empty())
            {
                return Err(
                    "Backends need a printable name and a command with no empty arguments".to_string()
                );
            }
        }
        Ok(profile_path)
    }

    fn save_locked(
        &self,
        profile: &mut AppProfile,
        profile_path: &Path,
        seccomp_apply_path: Option<&Path>,
    ) -> Result<AppProfile, String> {
        // Caller must hold SAVE_LOCK. Runtime first: if the profile write then
        // fails, roll the runtime back to the previously stored profile so the
        // two files never disagree.
        let previous = self.get(&profile.id).ok();
        self.write_runtime_only(profile, seccomp_apply_path)?;
        if let Err(err) = atomic_write_json(profile_path, profile) {
            if let Some(old) = previous {
                let _ = self.write_runtime_only(&old, seccomp_apply_path);
            } else if let Ok(runtime_path) = self.runtime_path(&profile.id) {
                let _ = fs::remove_file(runtime_path);
            }
            return Err(err);
        }
        invalidate_profiles_cache();

        Ok(profile.clone())
    }

    /// Validate, sync invariants and write. Caller must hold SAVE_LOCK.
    fn save_unlocked(
        &self,
        profile: &mut AppProfile,
        seccomp_apply_path: Option<&Path>,
    ) -> Result<AppProfile, String> {
        let profile_path = self.validate_profile_before_save(profile)?;
        sync_profile_invariants(profile);
        self.save_locked(profile, &profile_path, seccomp_apply_path)
    }

    pub fn save(
        &self,
        profile: &mut AppProfile,
        seccomp_apply_path: Option<&Path>,
    ) -> Result<AppProfile, String> {
        let _save_guard = SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        self.save_unlocked(profile, seccomp_apply_path)
    }

    /// Perform a read-modify-write update under SAVE_LOCK so concurrent edits
    /// (preset switches, Activity grants) never lose updates.
    pub fn update<F>(
        &self,
        id: &str,
        seccomp_apply_path: Option<&Path>,
        mutate: F,
    ) -> Result<AppProfile, String>
    where
        F: FnOnce(&mut AppProfile) -> Result<(), String>,
    {
        let _save_guard = SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut profile = self.get(id)?;
        mutate(&mut profile)?;
        self.save_unlocked(&mut profile, seccomp_apply_path)
    }

    /// Write only the resolved runtime `<id>.sandbox.json` without modifying the persisted
    /// profile JSON (used by declared-backend launches that need ephemeral runtime flags such
    /// as `allowLocalBinding` on macOS).
    pub fn write_runtime_only(
        &self,
        profile: &AppProfile,
        seccomp_apply_path: Option<&Path>,
    ) -> Result<(), String> {
        let runtime_path = self.runtime_path(&profile.id)?;
        let runtime_cfg = runtime_config_for(profile, seccomp_apply_path);
        atomic_write_json(&runtime_path, &runtime_cfg)
    }

    fn find_duplicate_app(
        &self,
        app_id: Option<&str>,
        command: &str,
    ) -> Result<Option<AppProfile>, String> {
        let trimmed = command.trim();
        let identity = command_identity(trimmed);
        let new_path = plain_path_command(trimmed).map(canonical_command_path);
        for profile in self.list()? {
            if app_id.is_some() && app_id == profile.app_id.as_deref() {
                return Ok(Some(profile));
            }
            let existing = profile.target.command.trim();
            // When both commands resolve to a single executable path, only
            // canonicalized path equality is a duplicate — two different
            // binaries sharing a basename are distinct apps, and symlink/`~`
            // aliases of the same binary still collide. macOS bundle
            // executables keep their full path even with trailing flags (the
            // path itself may contain spaces). Wrapper commands (`flatpak
            // run …`, bare names with flags) parse ambiguously and fall
            // through to the basename identity.
            let existing_path = plain_path_command(existing).map(canonical_command_path);
            if let (Some(a), Some(b)) = (&new_path, &existing_path) {
                if a == b {
                    return Ok(Some(profile));
                }
                continue;
            }
            if !identity.is_empty() && command_identity(existing) == identity {
                return Ok(Some(profile));
            }
        }
        Ok(None)
    }

    pub fn create_from_preset(
        &self,
        input: CreateProfileInput,
        seccomp_apply_path: Option<&Path>,
    ) -> Result<AppProfile, String> {
        let command = input.command.trim().to_string();
        if command.is_empty() {
            return Err("Command / executable path cannot be empty".to_string());
        }
        let name = input.name.trim().to_string();
        if name.is_empty() {
            return Err("Application name cannot be empty".to_string());
        }

        // Hold SAVE_LOCK across the duplicate check, ID allocation and the
        // write so two concurrent creates cannot both pass the guard.
        let _save_guard = SAVE_LOCK.lock().unwrap_or_else(|e| e.into_inner());

        if let Some(existing) = self.find_duplicate_app(input.app_id.as_deref(), &command)? {
            return Err(format!(
                "A sandbox for \"{}\" already exists (profile \"{}\"). Edit it instead of creating a new one.",
                existing.name, existing.id
            ));
        }

        let id = match input.id {
            Some(explicit) => {
                validate_profile_id(&explicit)?;
                if self.profiles_dir.join(format!("{explicit}.json")).exists() {
                    return Err(format!("Profile '{explicit}' already exists"));
                }
                explicit
            }
            None => self.next_unique_id(&name),
        };

        let working_dir = input
            .working_dir
            .map(|w| w.trim().to_string())
            .filter(|w| !w.is_empty());

        // Identity: catalog-provided dirs plus existence-checked dirs derived
        // from the app's name/binary/flatpak id (preset-independent).
        let home = dirs::home_dir();
        let mut own_data_dirs: Vec<String> = input
            .own_data_dirs
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if let Some(h) = home.as_ref() {
            for derived in derive_own_data_dirs(&input.name, &input.command, input.app_id.as_deref(), h) {
                if !own_data_dirs.iter().any(|d| d == &derived) {
                    own_data_dirs.push(derived);
                }
            }
        }

        let custom_preset = match input
            .custom_preset_id
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(preset_id) => {
                let presets = self
                    .custom_presets
                    .as_ref()
                    .ok_or("Custom presets are unavailable")?;
                let preset = presets.get(preset_id)?;
                if !preset_applies_to(&preset, input.category) {
                    return Err(format!(
                        "Preset \"{}\" is not available for this application",
                        preset.name
                    ));
                }
                Some(preset)
            }
            None => None,
        };

        let mut sandbox = match &custom_preset {
            Some(preset) => preset.config.clone(),
            None => {
                let mut sandbox = build_preset_sandbox(
                    input.category,
                    &input.preset_id,
                    input.app_type,
                    working_dir.as_deref(),
                )?;

                // Catalog deltas: additive only (mirror of scripts/build-catalog.ts applyDeltas).
                // Trust boundary: skip blank entries and wildcard domains, which would defeat
                // network isolation (the build script rejects them via the runtime schema).
                for path in &input.extra_allow_write {
                    let trimmed = path.trim();
                    if !trimmed.is_empty()
                        && !sandbox
                            .filesystem
                            .allow_write
                            .iter()
                            .any(|e| entry_path(e) == trimmed)
                    {
                        sandbox.filesystem.allow_write.push(literal_if_glob(trimmed));
                    }
                }
                for domain in &input.extra_allowed_domains {
                    let trimmed = domain.trim();
                    if trimmed.is_empty() || trimmed.contains('*') || trimmed.contains(' ') {
                        continue;
                    }
                    super::presets::push_unique(&mut sandbox.network.allowed_domains, trimmed);
                }
                if let Some(extra) = input.extra_capabilities {
                    let caps = sandbox.capabilities.get_or_insert_with(Default::default);
                    caps.display |= extra.display;
                    caps.gpu |= extra.gpu;
                    caps.audio_playback |= extra.audio_playback;
                    caps.audio_capture |= extra.audio_capture;
                    caps.video_capture |= extra.video_capture;
                    caps.desktop_portals |= extra.desktop_portals;
                    caps.clipboard |= extra.clipboard;
                    caps.pty |= extra.pty;
                }
                sandbox
            }
        };

        let inference_servers = input.inference_servers;
        if input.category == AppCategory::AiAgent {
            // Explicit choice replaces the preset's loopback entries (local-offline trio).
            if let Some(entries) = inference_servers.as_ref().filter(|e| !e.is_empty()) {
                super::presets::strip_loopback_rules(&mut sandbox.network);
                for entry in entries {
                    for rule in super::presets::inference_rules(entry) {
                        super::presets::push_unique(&mut sandbox.network.allowed_domains, &rule);
                    }
                }
            }
        }

        // Absolute copies for the UI guard: folder pickers yield absolute paths that
        // would not string-match the declared `~` forms.
        let own_data_dirs_resolved: Vec<String> = own_data_dirs
            .iter()
            .filter_map(|d| crate::sessions::expand_tilde_working_dir(Some(d), home.as_deref()))
            .map(|p| p.to_string_lossy().into_owned())
            .collect();

        // Own data/config dirs stay writable for both builtin and custom presets;
        // a preset deny that exactly covers one is dropped (identity layer wins).
        merge_own_data_dirs(&mut sandbox, &own_data_dirs);
        strip_deny_covering_own_dirs(&mut sandbox, &[&own_data_dirs, &own_data_dirs_resolved]);

        let mut profile = AppProfile {
            schema_version: 1,
            id,
            name,
            app_type: input.app_type,
            category: input.category,
            preset_id: input.preset_id,
            customized: false,
            custom_preset_id: custom_preset.as_ref().map(|p| p.id.clone()),
            expert_mode: false,
            inference_servers,
            backends: vec![],
            own_data_dirs,
            own_data_dirs_resolved,
            use_host_app_data: input.use_host_app_data,
            icon: input.icon.filter(|s| !s.trim().is_empty()),
            app_id: input
                .app_id
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            target: AppTarget {
                command,
                parameters: input.parameters,
                args: vec![],
                working_dir,
                chromium_proxy_hint: input.chromium_proxy_hint,
            },
            launcher: LauncherState::default(),
            sandbox,
        };

        // Already holding SAVE_LOCK (see above): write directly instead of
        // re-entering save(), which would deadlock on the non-reentrant lock.
        self.save_unlocked(&mut profile, seccomp_apply_path)
    }

    pub fn apply_preset(
        &self,
        id: &str,
        category: AppCategory,
        preset_id: &str,
        seccomp_apply_path: Option<&Path>,
    ) -> Result<AppProfile, String> {
        self.update(id, seccomp_apply_path, |profile| {
            let mut next_sandbox = build_preset_sandbox(
                category,
                preset_id,
                profile.app_type,
                profile.target.working_dir.as_deref(),
            )?;

            profile.category = category;
            profile.preset_id = preset_id.to_string();
            profile.customized = false;
            profile.custom_preset_id = None;
            backfill_own_data_dirs(profile);
            merge_own_data_dirs(&mut next_sandbox, &profile.own_data_dirs);
            strip_deny_covering_own_dirs(
                &mut next_sandbox,
                &[&profile.own_data_dirs, &profile.own_data_dirs_resolved],
            );
            profile.sandbox = next_sandbox;

            // Keep the marker and its rules in sync: re-merge on ai-agent, drop
            // the marker elsewhere (save() rejects markers on other categories).
            if category == AppCategory::AiAgent {
                if let Some(entries) = profile.inference_servers.clone().filter(|e| !e.is_empty()) {
                    super::presets::strip_loopback_rules(&mut profile.sandbox.network);
                    for entry in entries {
                        for rule in super::presets::inference_rules(&entry) {
                            super::presets::push_unique(&mut profile.sandbox.network.allowed_domains, &rule);
                        }
                    }
                }
            } else {
                profile.inference_servers = None;
            }
            Ok(())
        })
    }

    pub fn apply_custom_preset(
        &self,
        id: &str,
        preset: &CustomPreset,
        seccomp_apply_path: Option<&Path>,
    ) -> Result<AppProfile, String> {
        self.update(id, seccomp_apply_path, |profile| {
            if !preset_applies_to(&preset, profile.category) {
                return Err(format!(
                    "Preset \"{}\" is not available for this application",
                    preset.name
                ));
            }
            profile.sandbox = preset.config.clone();
            backfill_own_data_dirs(profile);
            merge_own_data_dirs(&mut profile.sandbox, &profile.own_data_dirs);
            strip_deny_covering_own_dirs(
                &mut profile.sandbox,
                &[&profile.own_data_dirs, &profile.own_data_dirs_resolved],
            );
            profile.custom_preset_id = Some(preset.id.clone());
            // The applied config IS the new baseline, so nothing differs from it.
            profile.customized = false;

            // Keep the marker and its rules in sync (same as apply_preset): the preset
            // config may carry loopback rules that don't match this profile's picks.
            if profile.category == AppCategory::AiAgent {
                if let Some(entries) = profile.inference_servers.clone().filter(|e| !e.is_empty()) {
                    super::presets::strip_loopback_rules(&mut profile.sandbox.network);
                    for entry in entries {
                        for rule in super::presets::inference_rules(&entry) {
                            super::presets::push_unique(&mut profile.sandbox.network.allowed_domains, &rule);
                        }
                    }
                }
            } else {
                profile.inference_servers = None;
            }
            Ok(())
        })
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        let profile_path = self.profile_path(id)?;
        let runtime_path = self.runtime_path(id)?;
        let wrapper_path = self.runtime_dir.join(format!("{id}.contain.sh"));

        // Derived files first, profile last: a failure leaves the profile
        // (and its retry) intact instead of orphaning runtime/wrapper files.
        let mut errors: Vec<String> = Vec::new();
        let runtime_err = match fs::remove_file(&runtime_path) {
            Ok(()) => None,
            Err(err) if err.kind() == ErrorKind::NotFound => None,
            Err(err) => Some(format!(
                "failed removing runtime config {}: {err}",
                runtime_path.display()
            )),
        };
        if let Some(e) = runtime_err {
            errors.push(e);
        }
        let wrapper_err = match fs::remove_file(&wrapper_path) {
            Ok(()) => None,
            Err(err) if err.kind() == ErrorKind::NotFound => None,
            Err(err) => Some(format!(
                "failed removing backend wrapper {}: {err}",
                wrapper_path.display()
            )),
        };
        if let Some(e) = wrapper_err {
            errors.push(e);
        }
        if !errors.is_empty() {
            return Err(errors.join("; "));
        }
        match fs::remove_file(&profile_path) {
            Ok(()) => {}
            Err(err) if err.kind() == ErrorKind::NotFound => {
                return Err(format!("Profile '{id}' not found"));
            }
            Err(err) => return Err(format!("Failed deleting profile '{id}': {err}")),
        }
        invalidate_profiles_cache();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::profiles::custom_presets::SaveCustomPresetInput;
    use crate::profiles::schema::BackendDecl;
    use crate::test_support::{profile_input, TempDir};
    use std::fs;

    #[test]
    fn test_quarantine_keeps_every_backup() {
        let tmp = TempDir::new("quarantine-twice");
        let store = tmp.store();
        fs::create_dir_all(&store.profiles_dir).unwrap();
        let path = store.profiles_dir.join("broken.json");

        fs::write(&path, b"{not json").unwrap();
        let (_, warnings) = store.list_with_warnings().unwrap();
        assert_eq!(warnings.len(), 1, "first corruption must warn");

        fs::write(&path, b"{also not json").unwrap();
        let (_, warnings) = store.list_with_warnings().unwrap();
        assert_eq!(warnings.len(), 1, "second corruption must warn");

        let backups: Vec<String> = fs::read_dir(&store.profiles_dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.starts_with("broken.json.invalid"))
            .collect();
        assert_eq!(backups.len(), 2, "both backups must survive: {backups:?}");
    }

    fn make_input(name: &str) -> CreateProfileInput {
        let mut input = profile_input(name);
        input.icon = Some("audacity".to_string());
        input.command = "/usr/bin/audacity".to_string();
        input.parameters = vec![CommandParameter {
            flag: "--new-instance".to_string(),
            value: None,
        }];
        input.working_dir = Some("~/Music".to_string());
        input
    }

    fn custom_preset_store(tmp: &TempDir) -> CustomPresetStore {
        CustomPresetStore::new(tmp.root.join("presets"))
    }

    fn store_with_presets(tmp: &TempDir) -> ProfileStore {
        let mut store = tmp.store();
        store.custom_presets = Some(custom_preset_store(tmp));
        store
    }

    fn test_preset(
        name: &str,
        scope: PresetScope,
        category_id: Option<AppCategory>,
    ) -> SaveCustomPresetInput {
        let mut config = build_preset_sandbox(
            AppCategory::AudioProduction,
            "offline-studio",
            AppType::Gui,
            None,
        )
        .expect("preset builds");
        config.filesystem.allow_write.push("/srv/custom-data".into());
        SaveCustomPresetInput {
            id: None,
            name: name.to_string(),
            scope,
            category_id,
            config,
        }
    }

    #[test]
    fn test_create_with_custom_preset_uses_preset_config() {
        let tmp = TempDir::new("custom-create");
        let presets = custom_preset_store(&tmp);
        let preset = presets
            .save(test_preset("My Studio", PresetScope::Global, None))
            .expect("save preset");

        let store = store_with_presets(&tmp);
        let mut input = make_input("Audacity");
        input.custom_preset_id = Some(preset.id.clone());
        input.extra_allow_write = vec!["/ignored/delta".to_string()];
        let created = store.create_from_preset(input, None).expect("create with preset");

        assert_eq!(created.custom_preset_id.as_deref(), Some(preset.id.as_str()));
        assert_eq!(created.sandbox, preset.config);
        assert!(!created.sandbox.filesystem.allow_write.iter().any(|e| entry_path(e) == "/ignored/delta"));
    }

    #[test]
    fn test_create_matches_category_scoped_presets() {
        let tmp = TempDir::new("custom-scope");
        let presets = custom_preset_store(&tmp);
        let matching = presets
            .save(test_preset(
                "Studio Only",
                PresetScope::Category,
                Some(AppCategory::AudioProduction),
            ))
            .expect("save preset");
        let other = presets
            .save(test_preset(
                "Browser Only",
                PresetScope::Category,
                Some(AppCategory::WebBrowser),
            ))
            .expect("save preset");

        let store = store_with_presets(&tmp);
        let mut input = make_input("Audacity");
        input.custom_preset_id = Some(matching.id.clone());
        store
            .create_from_preset(input, None)
            .expect("preset for the same category must be accepted");

        let mut input = make_input("Firefox");
        input.command = "/usr/bin/firefox".to_string();
        input.custom_preset_id = Some(other.id.clone());
        store
            .create_from_preset(input, None)
            .expect_err("preset for another category must be rejected");
    }

    #[test]
    fn test_create_rejects_unknown_preset() {
        let tmp = TempDir::new("custom-unknown");
        let store = store_with_presets(&tmp);
        let mut input = make_input("Audacity");
        input.custom_preset_id = Some("does-not-exist".to_string());
        store
            .create_from_preset(input, None)
            .expect_err("unknown preset must be rejected");
    }

    #[test]
    fn test_apply_custom_preset_sets_sandbox_marker_and_customized() {
        let tmp = TempDir::new("custom-apply");
        let presets = custom_preset_store(&tmp);
        let preset = presets
            .save(test_preset("Apply Me", PresetScope::Global, None))
            .expect("save preset");

        let store = store_with_presets(&tmp);
        store.create_from_preset(make_input("Audacity"), None).expect("create");
        let applied = store
            .apply_custom_preset("audacity", &preset, None)
            .expect("apply custom preset");
        assert_eq!(applied.sandbox, preset.config);
        assert_eq!(applied.custom_preset_id.as_deref(), Some(preset.id.as_str()));
        // Applied config is the new baseline → nothing differs from it.
        assert!(!applied.customized);
    }

    #[test]
    fn test_apply_custom_preset_resyncs_inference_rules() {
        let tmp = TempDir::new("custom-inference");
        let presets = custom_preset_store(&tmp);
        // Preset config keeps the preset's loopback trio; the profile picks ollama.
        let config = build_preset_sandbox(AppCategory::AiAgent, "local-offline", AppType::Tui, None)
            .expect("preset builds");
        let preset = presets
            .save(SaveCustomPresetInput {
                id: None,
                name: "Inference Preset".to_string(),
                scope: PresetScope::Global,
                category_id: None,
                config,
            })
            .expect("save preset");

        let store = store_with_presets(&tmp);
        let mut input = make_input("Agent");
        input.category = AppCategory::AiAgent;
        input.app_type = AppType::Tui;
        input.preset_id = "local-offline".to_string();
        input.inference_servers = Some(vec![InferenceServerEntry {
            server_id: "ollama".to_string(),
            host: "localhost".to_string(),
            port: 11434,
        }]);
        let created = store.create_from_preset(input, None).expect("create");
        assert!(created.sandbox.network.allowed_domains.contains(&"localhost:11434".to_string()));

        let applied = store
            .apply_custom_preset(&created.id, &preset, None)
            .expect("apply");
        // Selected server's rules are re-added; the preset's stale trio rules are gone.
        assert!(applied.sandbox.network.allowed_domains.contains(&"[::1]:11434".to_string()));
        assert!(applied.sandbox.network.allowed_domains.contains(&"127.0.0.1:11434".to_string()));
        assert!(!applied.sandbox.network.allowed_domains.contains(&"localhost:8080".to_string()));
        assert!(!applied.sandbox.network.allowed_domains.contains(&"127.0.0.1:1234".to_string()));
    }

    #[test]
    fn test_save_and_get_writes_dual_files_atomically() {
        let tmp = TempDir::new("dual");
        let store = tmp.store();
        let seccomp = PathBuf::from("/usr/lib/sandbox-it/apply-seccomp");

        let created = store
            .create_from_preset(make_input("Audacity"), Some(&seccomp))
            .expect("create should succeed");
        assert_eq!(created.id, "audacity");
        assert_eq!(created.target.args, vec!["--new-instance"]);

        let loaded = store.get("audacity").expect("get should succeed");
        assert_eq!(loaded.name, "Audacity");

        let runtime_path = store.runtime_dir.join("audacity.sandbox.json");
        assert!(runtime_path.is_file());
        let runtime_raw: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&runtime_path).unwrap()).unwrap();
        let obj = runtime_raw.as_object().unwrap();
        assert!(!obj.contains_key("schemaVersion"));
        assert!(!obj.contains_key("prompts"));
        assert!(!obj.contains_key("target"));
        assert_eq!(
            obj["seccomp"]["applyPath"],
            "/usr/lib/sandbox-it/apply-seccomp"
        );
    }

    #[test]
    fn test_list_returns_sorted_profiles_and_ignores_non_json() {
        let tmp = TempDir::new("list");
        let store = tmp.store();

        let mut zed = make_input("Zed");
        zed.command = "/usr/bin/zed".to_string();
        store.create_from_preset(zed, None).expect("create zed");
        store
            .create_from_preset(make_input("Audacity"), None)
            .expect("create audacity");
        fs::write(store.profiles_dir.join("audacity.json.tmp.999"), b"junk").unwrap();
        fs::write(store.profiles_dir.join("README.txt"), b"ignore").unwrap();
        fs::write(store.profiles_dir.join("corrupt.json"), b"{not valid json").unwrap();

        let listed = store.list().expect("list should succeed");
        let names: Vec<_> = listed.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["Audacity", "Zed"]);
    }

    #[test]
    fn test_delete_removes_profile_runtime_and_wrapper_files() {
        let tmp = TempDir::new("delete");
        let store = tmp.store();

        store
            .create_from_preset(make_input("Audacity"), None)
            .expect("create");
        let wrapper_path = store.runtime_dir.join("audacity.contain.sh");
        fs::write(&wrapper_path, "#!/usr/bin/env bash\n").unwrap();
        assert!(store.profiles_dir.join("audacity.json").is_file());
        assert!(store.runtime_dir.join("audacity.sandbox.json").is_file());
        assert!(wrapper_path.is_file());

        store.delete("audacity").expect("delete should succeed");
        assert!(!store.profiles_dir.join("audacity.json").exists());
        assert!(!store.runtime_dir.join("audacity.sandbox.json").exists());
        assert!(!wrapper_path.exists());
        assert!(store.delete("audacity").is_err());
    }

    #[test]
    fn test_save_rejects_blank_backends() {
        let tmp = TempDir::new("backends");
        let store = tmp.store();
        let mut profile = store
            .create_from_preset(make_input("Audacity"), None)
            .expect("create");

        profile.backends = vec![BackendDecl {
            name: "  ".to_string(),
            command: vec!["x".to_string()],
        }];
        assert!(store.save(&mut profile, None).is_err(), "blank name rejected");

        profile.backends = vec![BackendDecl {
            name: "relay".to_string(),
            command: vec![],
        }];
        assert!(store.save(&mut profile, None).is_err(), "empty command rejected");

        profile.backends = vec![BackendDecl {
            name: "relay".to_string(),
            command: vec!["browse".to_string(), " ".to_string()],
        }];
        assert!(store.save(&mut profile, None).is_err(), "blank argv entry rejected");

        profile.backends = vec![BackendDecl {
            name: "foo\nbar".to_string(),
            command: vec!["x".to_string()],
        }];
        assert!(store.save(&mut profile, None).is_err(), "newline in name rejected");

        profile.backends = vec![BackendDecl {
            name: "foo\x01bar".to_string(),
            command: vec!["x".to_string()],
        }];
        assert!(store.save(&mut profile, None).is_err(), "control char in name rejected");

        profile.backends = vec![BackendDecl {
            name: "relay".to_string(),
            command: vec!["browse".to_string(), "serve".to_string()],
        }];
        assert!(store.save(&mut profile, None).is_ok(), "valid backend accepted");
    }

    #[test]
    fn test_store_rejects_traversal_id() {
        let tmp = TempDir::new("traversal");
        let store = tmp.store();

        assert!(store.get("../secret").is_err());
        assert!(store.delete("../secret").is_err());

        let mut bad_input = make_input("Evil");
        bad_input.id = Some("../evil".to_string());
        assert!(store.create_from_preset(bad_input, None).is_err());
    }

    #[test]
    fn test_apply_preset_resets_sandbox() {
        let tmp = TempDir::new("apply");
        let store = tmp.store();

        let mut profile = store
            .create_from_preset(make_input("Audacity"), None)
            .expect("create");
        profile.customized = true;
        profile
            .sandbox
            .network
            .allowed_domains
            .push("custom.example.com:443".to_string());
        store.save(&mut profile, None).expect("save customized");

        let reset = store
            .apply_preset("audacity", AppCategory::AudioProduction, "connected-studio", None)
            .expect("apply_preset");
        assert!(!reset.customized);
        assert_eq!(reset.preset_id, "connected-studio");
        assert_eq!(reset.sandbox.network.disabled, Some(true));
    }

    #[test]
    fn test_apply_preset_remerges_own_data_dirs() {
        let tmp = TempDir::new("apply-identity");
        let store = tmp.store();
        let mut input = make_input("Audacity");
        input.own_data_dirs = vec!["~/.config/App".to_string()];
        let created = store.create_from_preset(input, None).expect("create");

        let reset = store
            .apply_preset(&created.id, AppCategory::AudioProduction, "connected-studio", None)
            .expect("apply_preset");
        assert!(
            reset
                .sandbox
                .filesystem
                .allow_write
                .iter()
                .any(|p| entry_path(p) == "~/.config/App"),
            "preset switch must re-merge own_data_dirs into allow_write"
        );
    }

    #[test]
    fn test_create_rejects_duplicate_app_id() {
        let tmp = TempDir::new("dup-appid");
        let store = tmp.store();

        let mut first = make_input("Firefox");
        first.app_id = Some("firefox".to_string());
        store.create_from_preset(first, None).expect("first");

        let mut second = make_input("Firefox Nightly");
        second.app_id = Some("firefox".to_string());
        second.command = "/usr/bin/firefox-nightly".to_string();
        let err = store
            .create_from_preset(second, None)
            .expect_err("duplicate app_id must be rejected");
        assert!(err.contains("already exists"));
    }

    #[test]
    fn test_create_rejects_legacy_duplicate_by_basename_case_insensitive() {
        let tmp = TempDir::new("dup-base");
        let store = tmp.store();

        let mut legacy = make_input("Firefox");
        legacy.command = "/usr/bin/firefox".to_string();
        store.create_from_preset(legacy, None).expect("legacy");

        let mut next = make_input("Firefox");
        next.command = "FIREFOX".to_string();
        let err = store
            .create_from_preset(next, None)
            .expect_err("basename duplicate must be rejected");
        assert!(err.contains("already exists"));

        let mut explicit = make_input("Firefox");
        explicit.id = Some("firefox-2".to_string());
        explicit.command = "/usr/bin/firefox".to_string();
        assert!(
            store.create_from_preset(explicit, None).is_err(),
            "explicit id with a duplicate command must be rejected"
        );
    }

    #[test]
    fn test_create_allows_distinct_apps() {
        let tmp = TempDir::new("distinct");
        let store = tmp.store();

        let mut a = make_input("Audacity");
        a.command = "/usr/bin/audacity".to_string();
        a.app_id = Some("audacity".to_string());
        store.create_from_preset(a, None).expect("first");

        let mut b = make_input("Zed");
        b.command = "/usr/bin/zed".to_string();
        b.app_id = Some("zed".to_string());
        store.create_from_preset(b, None).expect("second distinct app");
    }

    #[test]
    fn test_same_slug_distinct_apps_get_suffix_not_blocked() {
        let tmp = TempDir::new("slug-suffix");
        let store = tmp.store();

        let mut a = make_input("Foo Bar");
        a.command = "/usr/bin/foo".to_string();
        store.create_from_preset(a, None).expect("first");

        let mut b = make_input("Foo-Bar");
        b.command = "/usr/bin/foobar".to_string();
        let second = store
            .create_from_preset(b, None)
            .expect("distinct command must not be blocked");
        assert_eq!(second.id, "foo-bar-2");
    }

    #[test]
    fn test_catalog_deltas_merge_onto_preset_config() {
        let tmp = TempDir::new("deltas");
        let store = tmp.store();

        let mut input = make_input("Antigravity");
        input.category = AppCategory::AiAgent;
        input.preset_id = "project-only".to_string();
        input.app_type = AppType::Tui;
        input.working_dir = Some("~/Projects".to_string());
        input.extra_allow_write = vec!["~/.config/Antigravity".to_string()];
        input.extra_allowed_domains = vec!["generativelanguage.googleapis.com:443".to_string()];
        input.extra_capabilities = Some(crate::profiles::schema::CapabilitiesConfig {
            audio_capture: true,
            ..Default::default()
        });

        let profile = store.create_from_preset(input, None).expect("create with deltas");
        assert!(
            profile
                .sandbox
                .filesystem
                .allow_write
                .iter()
                .any(|p| entry_path(p) == "~/.config/Antigravity"),
            "extra_allow_write must be merged"
        );
        assert!(
            profile
                .sandbox
                .network
                .allowed_domains
                .iter()
                .any(|d| d == "generativelanguage.googleapis.com:443"),
            "extra_allowed_domains must be merged"
        );
        let caps = profile.sandbox.capabilities.expect("capabilities present");
        assert!(caps.audio_capture, "extra capability must be OR-ed in");
        assert!(caps.pty, "preset capability must survive the merge");
        assert!(
            profile
                .sandbox
                .filesystem
                .deny_read
                .iter()
                .any(|p| entry_path(p) == "~/.ssh"),
            "baseline deny list must survive the merge"
        );
    }

    #[test]
    fn test_own_data_dirs_seed_for_all_presets() {
        // Non-custom: seeded into allow_write and recorded on the profile.
        let tmp = TempDir::new("own-dirs");
        let store = tmp.store();
        let mut input = make_input("OwnDirs");
        input.name = "OwnDirsNoExist".to_string();
        input.command = "/usr/bin/owntest-noexist".to_string();
        input.own_data_dirs = vec!["~/.config/App".to_string()];
        let profile = store.create_from_preset(input, None).expect("create");
        assert!(
            profile
                .sandbox
                .filesystem
                .allow_write
                .iter()
                .any(|p| entry_path(p) == "~/.config/App"),
            "own_data_dirs must be seeded into allow_write"
        );
        assert_eq!(profile.own_data_dirs, vec!["~/.config/App".to_string()]);
        let home = dirs::home_dir().expect("home dir");
        assert_eq!(
            profile.own_data_dirs_resolved,
            vec![home.join(".config/App").to_string_lossy().into_owned()],
            "own_data_dirs must carry absolute resolved copies"
        );

        // Custom preset: identity is seeded into allow_write too (spec: every
        // preset gets the app's identity layer at creation).
        let tmp2 = TempDir::new("own-dirs-custom");
        let presets = custom_preset_store(&tmp2);
        let preset = presets
            .save(test_preset("Mine", PresetScope::Global, None))
            .expect("save preset");
        let store2 = store_with_presets(&tmp2);
        let mut input2 = make_input("OwnDirs2");
        input2.name = "OwnDirs2NoExist".to_string();
        input2.command = "/usr/bin/owntest2-noexist".to_string();
        input2.custom_preset_id = Some(preset.id.clone());
        input2.own_data_dirs = vec!["~/.config/App".to_string()];
        let created = store2.create_from_preset(input2, None).expect("create with preset");
        assert!(
            created
                .sandbox
                .filesystem
                .allow_write
                .iter()
                .any(|p| entry_path(p) == "~/.config/App"),
            "custom preset creation must seed identity dirs into allow_write"
        );
        assert_eq!(created.own_data_dirs, vec!["~/.config/App".to_string()]);
        assert_eq!(
            created.own_data_dirs_resolved,
            vec![home.join(".config/App").to_string_lossy().into_owned()],
            "custom presets record resolved copies too"
        );
    }

    #[test]
    fn test_derive_own_data_dirs_existence_checked() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("sandbox-it-derive-{unique}"));
        fs::create_dir_all(root.join(".config/TestApp")).unwrap();
        fs::create_dir_all(root.join(".var/app/com.example.App")).unwrap();
        fs::create_dir_all(root.join("Library/Application Support/TestApp")).unwrap();
        fs::create_dir_all(root.join("Library/Caches/TestApp")).unwrap();
        fs::create_dir_all(root.join("Library/Application Support/com.example.App")).unwrap();

        let derived = derive_own_data_dirs("TestApp", "/usr/bin/testapp", Some("com.example.App"), &root);
        let mut expected = vec![
            "~/.config/TestApp",
            "~/.var/app/com.example.App",
            "~/Library/Application Support/TestApp",
            "~/Library/Caches/TestApp",
            "~/Library/Application Support/com.example.App",
        ];
        // Case-insensitive filesystems resolve the lowercased identity too; check the fs, not the OS.
        if root.join(".config/testapp").is_dir() {
            expected.insert(1, "~/.config/testapp");
        }
        assert_eq!(derived, expected);

        // Names with no existing dirs derive nothing — never a blind grant.
        assert!(derive_own_data_dirs("ZzNoSuchApp", "/usr/bin/zznoexist", None, &root).is_empty());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_derive_own_data_dirs_includes_home_dot_form() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("sandbox-it-dotdir-{unique}"));
        fs::create_dir_all(root.join(".TestApp")).unwrap();
        fs::create_dir_all(root.join(".ssh")).unwrap();

        let derived = derive_own_data_dirs("TestApp", "/usr/bin/testapp", None, &root);
        assert!(derived.contains(&"~/.TestApp".to_string()));

        // A name that collides with a sensitive dir must never be derived.
        assert!(!derive_own_data_dirs("Ssh", "/usr/bin/ssh", None, &root)
            .contains(&"~/.ssh".to_string()));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_derive_flatpak_command_uses_app_id_not_wrapper() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("sandbox-it-derive-fp-{unique}"));
        fs::create_dir_all(root.join(".var/app/org.mozilla.firefox")).unwrap();
        fs::create_dir_all(root.join(".config/flatpak")).unwrap();

        let derived = derive_own_data_dirs("Firefox", "flatpak run org.mozilla.firefox", None, &root);
        assert!(derived.contains(&"~/.var/app/org.mozilla.firefox".to_string()));
        // The wrapper name must never become a candidate (global flatpak dirs).
        assert!(!derived.iter().any(|d| d.contains("flatpak")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_command_identity_handles_args_and_flatpak() {
        assert_eq!(command_identity("/usr/bin/foo --flag"), "foo");
        assert_eq!(command_identity("flatpak run org.example.App"), "org.example.App");
        assert_eq!(command_identity("flatpak run --user org.example.App"), "org.example.App");
        assert_eq!(command_identity("/Applications/Foo.app/Contents/MacOS/foo"), "foo");
        assert_eq!(
            command_identity("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"),
            "google chrome"
        );
        assert_eq!(
            command_identity("/Applications/Google Drive.app/Contents/MacOS/Google Drive"),
            "google drive"
        );
        assert_eq!(
            command_identity(
                "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome --incognito"
            ),
            "google chrome"
        );
    }

    #[test]
    fn test_identity_names_trims_and_drops_empties() {
        // Both own-dir derivation and denial-driven auto-allow share this helper,
        // so its contract (trimmed name + identity, empties dropped) is load-bearing.
        assert_eq!(
            identity_names("  Foo  ", "/usr/bin/foo --flag"),
            vec!["Foo".to_string(), "foo".to_string()]
        );
        assert_eq!(identity_names("", "/usr/bin/foo"), vec!["foo".to_string()]);
        assert_eq!(identity_names("Foo", ""), vec!["Foo".to_string()]);
    }

    #[test]
    fn test_duplicate_guard_distinguishes_same_basename_paths() {
        let tmp = TempDir::new("dup-basename");
        let store = tmp.store();
        let bin1 = tmp.root.join("bin1");
        let bin2 = tmp.root.join("bin2");
        fs::create_dir_all(&bin1).unwrap();
        fs::create_dir_all(&bin2).unwrap();
        fs::write(bin1.join("foo"), b"#!/bin/sh\n").unwrap();
        fs::write(bin2.join("foo"), b"#!/bin/sh\n").unwrap();

        let mut a = make_input("FooA");
        a.command = bin1.join("foo").to_string_lossy().into_owned();
        store.create_from_preset(a, None).expect("first foo");

        let mut b = make_input("FooB");
        b.command = bin2.join("foo").to_string_lossy().into_owned();
        assert!(
            store.create_from_preset(b, None).is_ok(),
            "different binaries named foo must not collide"
        );

        let mut c = make_input("FooC");
        c.command = bin1.join("foo").to_string_lossy().into_owned();
        assert!(
            store.create_from_preset(c, None).is_err(),
            "the same binary must collide"
        );
    }

    #[test]
    fn test_duplicate_guard_catches_wrappers_and_symlink_aliases() {
        let tmp = TempDir::new("dup-wrapper-symlink");
        let store = tmp.store();

        // Path-prefixed flatpak wrapper: flag variants must not evade the guard.
        let mut fp = make_input("FlatpakFoo");
        fp.command = "/usr/bin/flatpak run --user org.example.foo".to_string();
        store.create_from_preset(fp, None).expect("flatpak foo");
        let mut fp2 = make_input("FlatpakFoo2");
        fp2.command = "/usr/bin/flatpak run org.example.foo".to_string();
        assert!(
            store.create_from_preset(fp2, None).is_err(),
            "flag variants of the same flatpak app must collide"
        );

        // A symlink to an existing binary is the same app after canonicalization.
        #[cfg(unix)]
        {
            let bin = tmp.root.join("bin");
            fs::create_dir_all(&bin).unwrap();
            fs::write(bin.join("bar"), b"#!/bin/sh\n").unwrap();
            std::os::unix::fs::symlink(bin.join("bar"), tmp.root.join("bar-link")).unwrap();
            let mut real = make_input("BarReal");
            real.command = bin.join("bar").to_string_lossy().into_owned();
            store.create_from_preset(real, None).expect("bar");
            let mut link = make_input("BarLink");
            link.command = tmp.root.join("bar-link").to_string_lossy().into_owned();
            assert!(
                store.create_from_preset(link, None).is_err(),
                "symlink to an existing binary must collide"
            );
        }
    }

    #[test]
    fn test_find_duplicate_app_distinguishes_macos_apps_with_spaces() {
        let tmp = TempDir::new("macos-spaces-dup");
        let store = tmp.store();
        let mut chrome = make_input("Google Chrome");
        chrome.command =
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".to_string();
        store.create_from_preset(chrome, None).expect("create chrome");

        let mut drive = make_input("Google Drive");
        drive.command = "/Applications/Google Drive.app/Contents/MacOS/Google Drive".to_string();
        assert!(
            store.create_from_preset(drive, None).is_ok(),
            "Google Drive.app must not collide with Google Chrome.app"
        );

        // Same executable basename under a different space-containing bundle:
        // full-path comparison must distinguish them (basename would collide).
        let mut chrome_beta = make_input("Chrome Beta");
        chrome_beta.command = "/Applications/Chrome Beta.app/Contents/MacOS/Chrome".to_string();
        assert!(
            store.create_from_preset(chrome_beta, None).is_ok(),
            "Chrome Beta.app/Chrome must not collide with Google Chrome.app/Google Chrome"
        );

        // Same bundle path — and the same bundle with a trailing flag — is a
        // duplicate.
        let mut chrome_again = make_input("Chrome Again");
        chrome_again.command =
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".to_string();
        assert!(
            store.create_from_preset(chrome_again, None).is_err(),
            "same bundle path must collide"
        );

        let mut chrome_flagged = make_input("Chrome Flagged");
        chrome_flagged.command =
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome --incognito".to_string();
        assert!(
            store.create_from_preset(chrome_flagged, None).is_err(),
            "same bundle path with trailing flag must collide"
        );
    }

    #[test]
    fn test_derive_own_data_dirs_rejects_unsafe_flatpak_ids() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("sandbox-it-derive-unsafe-{unique}"));
        fs::create_dir_all(root.join(".var/app/.hidden")).unwrap();
        for bad in [".", "..", ".hidden", "foo."] {
            let derived = derive_own_data_dirs("App", "/usr/bin/nonexistent", Some(bad), &root);
            assert!(
                !derived.iter().any(|d| d.starts_with("~/.var/app/")),
                "unsafe app_id {bad:?} must not match ~/.var/app: {derived:?}"
            );
        }
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn test_apply_preset_backfills_host_app_data_profiles() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let name = format!("SbxHostBackfill{unique}");
        let rel = format!(".config/{name}");
        let home = dirs::home_dir().expect("home");

        let tmp = TempDir::new("host-backfill");
        let store = tmp.store();
        let mut input = make_input(&name);
        input.command = "/usr/bin/sbxhostbackfill-noexist".to_string();
        input.use_host_app_data = true;
        let created = store.create_from_preset(input, None).expect("create");
        assert!(created.own_data_dirs.is_empty());

        fs::create_dir_all(home.join(&rel)).unwrap();
        let applied = store
            .apply_preset(&created.id, AppCategory::AudioProduction, "offline-studio", None)
            .expect("apply");
        fs::remove_dir_all(home.join(&rel)).unwrap();

        assert!(
            applied.own_data_dirs.iter().any(|d| d == &format!("~/{rel}")),
            "use_host_app_data profile must backfill identity dirs on preset apply"
        );
    }

    #[test]
    fn test_merge_own_data_dirs_preserves_literal_for_glob_paths() {
        let tmp = TempDir::new("own-dirs-literal");
        let store = tmp.store();
        let mut input = make_input("GlobApp");
        input.own_data_dirs = vec!["/tmp/dir[1]".to_string()];
        let created = store.create_from_preset(input, None).expect("create");
        let applied = store
            .apply_preset(&created.id, AppCategory::AudioProduction, "offline-studio", None)
            .expect("apply");
        assert!(
            applied.sandbox.filesystem.allow_write.iter().any(|e| matches!(
                e,
                crate::profiles::schema::FilesystemPathEntry::Literal { path, literal: true }
                    if path == "/tmp/dir[1]"
            )),
            "glob own_data_dirs must remain literal: true after preset switch: {:?}",
            applied.sandbox.filesystem.allow_write
        );
    }

    #[test]
    fn test_delete_preserves_profile_when_derived_removal_fails() {
        let tmp = TempDir::new("delete-preserve");
        let store = tmp.store();
        let created = store.create_from_preset(make_input("KeepOnFail"), None).expect("create");
        let runtime_path = store.runtime_path(&created.id).expect("runtime path");
        let profile_path = store.profile_path(&created.id).expect("profile path");

        // Replace runtime file with a non-empty directory so fs::remove_file fails.
        fs::remove_file(&runtime_path).unwrap();
        fs::create_dir_all(runtime_path.join("blocker")).unwrap();

        let err = store.delete(&created.id);
        assert!(err.is_err(), "delete must fail when runtime removal fails");
        assert!(
            profile_path.exists(),
            "profile JSON must remain intact when derived removal fails"
        );
        let _ = fs::remove_dir_all(&runtime_path);
    }

    #[test]
    fn test_apply_preset_backfills_legacy_identity_dirs() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let name = format!("SbxLegacy{unique}");
        let rel = format!(".config/{name}");
        let home = dirs::home_dir().expect("home");

        let tmp = TempDir::new("legacy-backfill");
        let store = tmp.store();
        let mut input = make_input(&name);
        input.command = "/usr/bin/sbxlegacy-noexist".to_string();
        // Dir absent at creation => own_data_dirs stays empty, like a legacy profile.
        let created = store.create_from_preset(input, None).expect("create");
        assert!(created.own_data_dirs.is_empty());
        fs::create_dir_all(home.join(&rel)).unwrap();

        let applied = store
            .apply_preset(&created.id, AppCategory::AudioProduction, "offline-studio", None)
            .expect("apply");
        assert!(
            applied.own_data_dirs.iter().any(|d| d == &format!("~/{rel}")),
            "legacy profile must backfill its identity dirs on preset apply"
        );
        assert!(
            applied
                .sandbox
                .filesystem
                .allow_write
                .iter()
                .any(|e| entry_path(e) == &format!("~/{rel}")),
            "backfilled dir must be writable"
        );
        fs::remove_dir_all(home.join(&rel)).unwrap();
    }

    #[test]
    fn test_apply_custom_preset_drops_deny_covering_own_dirs() {
        let tmp = TempDir::new("custom-deny-strip");
        let presets = custom_preset_store(&tmp);
        let mut input = test_preset("DenyStrip", PresetScope::Global, None);
        input.config.filesystem.deny_write.push("~/.config/App".into());
        let preset = presets.save(input).expect("save preset");

        let store = store_with_presets(&tmp);
        let mut ci = make_input("DenyApp");
        ci.own_data_dirs = vec!["~/.config/App".to_string()];
        store.create_from_preset(ci, None).expect("create");

        let applied = store.apply_custom_preset("denyapp", &preset, None).expect("apply");
        assert!(
            applied
                .sandbox
                .filesystem
                .allow_write
                .iter()
                .any(|e| entry_path(e) == "~/.config/App"),
            "identity dir must stay writable"
        );
        assert!(
            !applied
                .sandbox
                .filesystem
                .deny_write
                .iter()
                .any(|e| entry_path(e) == "~/.config/App"),
            "preset deny exactly covering an identity dir must be dropped"
        );
    }

    #[test]
    fn test_create_honors_use_host_app_data() {
        let tmp = TempDir::new("host-app-data-create");
        let store = tmp.store();
        let mut input = make_input("HostFlagApp");
        input.use_host_app_data = true;
        let profile = store.create_from_preset(input, None).expect("create");
        assert!(profile.use_host_app_data, "creation must carry useHostAppData");
    }

    #[test]
    fn test_use_host_app_data_skips_redirect_grant() {
        let tmp = TempDir::new("host-app-data");
        let store = tmp.store();
        let mut input = make_input("HostApp");
        // Cli uses the XDG app-data redirect on Linux and macOS alike.
        input.app_type = AppType::Cli;
        let mut profile = store.create_from_preset(input, None).expect("create");
        let redirect = crate::paths::app_data_dir(&profile.id)
            .expect("data dir")
            .to_string_lossy()
            .into_owned();

        let mut cfg = crate::profiles::schema::SandboxRuntimeConfig::default();
        ensure_runtime_app_data_allow_write(&profile, &mut cfg);
        assert!(
            cfg.filesystem
                .allow_write
                .iter()
                .any(|p| entry_path(p) == redirect.as_str()),
            "redirect dir should be granted by default: {:?}",
            cfg.filesystem.allow_write
        );

        profile.use_host_app_data = true;
        let mut cfg2 = crate::profiles::schema::SandboxRuntimeConfig::default();
        ensure_runtime_app_data_allow_write(&profile, &mut cfg2);
        assert!(
            !cfg2
                .filesystem
                .allow_write
                .iter()
                .any(|p| entry_path(p) == redirect.as_str()),
            "useHostAppData must suppress the redirect grant"
        );
    }

    #[test]
    fn test_delta_guard_skips_blank_and_wildcard_entries() {
        let tmp = TempDir::new("delta-guard");
        let store = tmp.store();

        let mut input = make_input("Weird");
        input.category = AppCategory::AiAgent;
        input.preset_id = "project-only".to_string();
        input.app_type = AppType::Tui;
        input.extra_allow_write = vec!["".to_string(), "  ".to_string()];
        input.extra_allowed_domains = vec!["*".to_string(), "example.com:443".to_string()];

        let profile = store.create_from_preset(input, None).expect("create with hostile deltas");
        assert!(
            !profile
                .sandbox
                .filesystem
                .allow_write
                .iter()
                .any(|p| entry_path(p).trim().is_empty()),
            "blank allow-write entries must be skipped"
        );
        assert!(
            profile.sandbox.network.allowed_domains.iter().any(|d| d == "example.com:443"),
            "valid domain must survive"
        );
    }

    #[test]
    fn test_chromium_hint_sets_unauthenticated_proxy_on_runtime_only() {
        let tmp = TempDir::new("chromium-hint");
        let store = tmp.store();

        let mut input = make_input("Chrome");
        input.command = "/usr/bin/chrome".to_string();
        input.category = AppCategory::AiAgent;
        input.preset_id = "project-only".to_string();
        input.app_type = AppType::Tui;
        input.chromium_proxy_hint = true;
        store.create_from_preset(input, None).expect("create hinted profile");

        let runtime_raw: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(store.runtime_dir.join("chrome.sandbox.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(runtime_raw["network"]["allowUnauthenticatedHttpProxy"], true);

        let profile_raw: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(store.profiles_dir.join("chrome.json")).unwrap()).unwrap();
        assert!(
            profile_raw["sandbox"]["network"]
                .get("allowUnauthenticatedHttpProxy")
                .is_none(),
            "stored profile must stay untouched"
        );

        store
            .create_from_preset(make_input("Firefox"), None)
            .expect("create unhinted profile");
        let plain_raw: serde_json::Value = serde_json::from_str(
            &fs::read_to_string(store.runtime_dir.join("firefox.sandbox.json")).unwrap(),
        )
        .unwrap();
        assert!(
            plain_raw["network"]
                .get("allowUnauthenticatedHttpProxy")
                .is_none(),
            "unhinted profiles must not get the flag"
        );
    }

    #[test]
    fn test_merged_delta_config_passes_srt_sidecar_zod_check() {
        let triple = env!("TAURI_ENV_TARGET_TRIPLE");
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let sidecar = manifest_dir.join("binaries").join(format!("srt-sidecar-{triple}"));
        let is_real_binary = fs::metadata(&sidecar).map(|m| m.len() > 1024).unwrap_or(false);
        assert!(
            is_real_binary,
            "compiled srt-sidecar expected at {} (run ./scripts/build-sidecar.sh)",
            sidecar.display()
        );

        let tmp = TempDir::new("sidecar-deltas");
        let store = tmp.store();

        let mut input = make_input("Antigravity");
        input.category = AppCategory::AiAgent;
        input.preset_id = "project-only".to_string();
        input.app_type = AppType::Tui;
        input.working_dir = Some("~/Projects".to_string());
        input.extra_allow_write = vec!["~/.config/Antigravity".to_string()];
        input.extra_allowed_domains = vec!["generativelanguage.googleapis.com:443".to_string()];
        input.extra_capabilities = Some(crate::profiles::schema::CapabilitiesConfig {
            audio_capture: true,
            ..Default::default()
        });

        store.create_from_preset(input, None).expect("create with deltas");
        let runtime_path = store.runtime_dir.join("antigravity.sandbox.json");
        let output = std::process::Command::new(&sidecar)
            .arg("--check-env")
            .arg("--settings")
            .arg(&runtime_path)
            .output()
            .expect("srt-sidecar should execute");
        assert!(
            output.status.success(),
            "srt-sidecar rejected merged delta config: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[derive(serde::Deserialize)]
    struct ParityFixture {
        category: AppCategory,
        preset: String,
        #[serde(rename = "appType")]
        app_type: AppType,
        defaults: ParityDefaults,
        expected: ParityExpected,
    }

    #[derive(serde::Deserialize)]
    struct ParityDefaults {
        extra_allow_write: Vec<String>,
        extra_allowed_domains: Vec<String>,
        own_data_dirs: Vec<String>,
        extra_capabilities: serde_json::Value,
    }

    #[derive(serde::Deserialize)]
    struct ParityExpected {
        allow_write_contains: Vec<String>,
        allowed_domains_contains: Vec<String>,
        capabilities_true: Vec<String>,
    }

    #[test]
    fn test_delta_merge_matches_shared_parity_fixture() {
        let fixture: ParityFixture = serde_json::from_str(include_str!(
            "../../../scripts/fixtures/delta-merge.json"
        ))
        .unwrap();
        let tmp = TempDir::new("delta-parity");
        let store = tmp.store();

        let name = format!("SbxParity{}", std::process::id());
        let mut input = make_input(&name);
        input.category = fixture.category;
        input.preset_id = fixture.preset;
        input.app_type = fixture.app_type;
        input.extra_allow_write = fixture.defaults.extra_allow_write;
        input.extra_allowed_domains = fixture.defaults.extra_allowed_domains;
        input.own_data_dirs = fixture.defaults.own_data_dirs;
        // CapabilitiesConfig serde is camelCase, so the fixture's keys
        // deserialize directly. Unknown keys must fail: both sides have to
        // agree on the capability set, not silently drop new keys.
        let caps: crate::profiles::schema::CapabilitiesConfig =
            serde_json::from_value(fixture.defaults.extra_capabilities.clone()).unwrap();
        let round_tripped = serde_json::to_value(&caps).unwrap();
        for key in fixture.defaults.extra_capabilities.as_object().unwrap().keys() {
            assert!(
                round_tripped.get(key).is_some(),
                "unknown capability key in fixture: {key}"
            );
        }
        input.extra_capabilities = Some(caps);

        let profile = store.create_from_preset(input, None).unwrap();
        for path in &fixture.expected.allow_write_contains {
            let matches: Vec<_> = profile
                .sandbox
                .filesystem
                .allow_write
                .iter()
                .filter(|e| entry_path(e) == path.as_str())
                .collect();
            assert_eq!(matches.len(), 1, "allow_write must contain {path} exactly once");
        }
        for domain in &fixture.expected.allowed_domains_contains {
            assert_eq!(
                profile
                    .sandbox
                    .network
                    .allowed_domains
                    .iter()
                    .filter(|d| d == &domain)
                    .count(),
                1,
                "allowed_domains must contain {domain} exactly once"
            );
        }
        let caps_value =
            serde_json::to_value(profile.sandbox.capabilities.as_ref().unwrap()).unwrap();
        for key in &fixture.expected.capabilities_true {
            assert_eq!(
                caps_value.get(key),
                Some(&serde_json::Value::Bool(true)),
                "capability {key} must be true"
            );
        }
    }

    fn inference_entry(server_id: &str, host: &str, port: u16) -> InferenceServerEntry {
        InferenceServerEntry {
            server_id: server_id.to_string(),
            host: host.to_string(),
            port,
        }
    }

    #[test]
    fn test_ipv6_inference_rules_pass_live_srt_sidecar_schema() {
        let triple = env!("TAURI_ENV_TARGET_TRIPLE");
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let sidecar = manifest_dir.join("binaries").join(format!("srt-sidecar-{triple}"));
        let is_real_binary = fs::metadata(&sidecar).map(|m| m.len() > 1024).unwrap_or(false);
        assert!(
            is_real_binary,
            "compiled srt-sidecar expected at {} (run ./scripts/build-sidecar.sh)",
            sidecar.display()
        );

        let tmp = TempDir::new("sidecar-ipv6");
        let store = tmp.store();

        let mut input = make_input("Opencode");
        input.category = AppCategory::AiAgent;
        input.preset_id = "project-only".to_string();
        input.inference_servers = Some(vec![inference_entry("ollama", "::1", 11434)]);

        let profile = store.create_from_preset(input, None).expect("create");
        let runtime_path = store.runtime_dir.join(format!("{}.sandbox.json", profile.id));
        let output = std::process::Command::new(&sidecar)
            .arg("--check-env")
            .arg("--settings")
            .arg(&runtime_path)
            .output()
            .expect("srt-sidecar should execute");
        assert!(
            output.status.success(),
            "srt-sidecar rejected IPv6 inference rules: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn test_concurrent_atomic_writes_leave_valid_file_and_no_temp_leftovers() {
        let tmp = TempDir::new("atomic-concurrent");
        let path = tmp.root.join("profile.json");
        let threads: Vec<std::thread::JoinHandle<()>> = (0..8)
            .map(|i| {
                let path = path.clone();
                std::thread::spawn(move || {
                    atomic_write_json(&path, &serde_json::json!({ "writer": i })).expect("write");
                })
            })
            .collect();
        for t in threads {
            t.join().expect("thread panicked");
        }
        let loaded: serde_json::Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("final file")).expect("valid json");
        assert!(loaded.get("writer").is_some());
        let leftovers = fs::read_dir(&tmp.root).unwrap().count();
        assert_eq!(leftovers, 1, "only the final file should remain, got {leftovers}");
    }

    #[test]
    fn test_inference_servers_round_trip_through_save() {
        let tmp = TempDir::new("inference-marker");
        let store = tmp.store();
        let mut input = make_input("Opencode");
        input.category = AppCategory::AiAgent;
        input.preset_id = "project-only".to_string();
        let mut profile = store.create_from_preset(input, None).expect("create");
        profile.inference_servers = Some(vec![inference_entry("ollama", "localhost", 11434)]);
        store.save(&mut profile, None).expect("save with inference entries");

        let loaded = store.get(&profile.id).expect("get");
        assert_eq!(loaded.inference_servers, profile.inference_servers);

        let raw = serde_json::to_value(&loaded).unwrap();
        let entries = raw["inferenceServers"].as_array().expect("camelCase key on the wire");
        assert_eq!(entries[0]["serverId"], "ollama");
        assert_eq!(entries[0]["host"], "localhost");
        assert_eq!(entries[0]["port"], 11434);
    }

    #[test]
    fn test_save_rejects_malformed_inference_entries() {
        let tmp = TempDir::new("inference-invalid");
        let store = tmp.store();

        let mut input = make_input("Bad");
        input.category = AppCategory::AiAgent;
        input.preset_id = "project-only".to_string();
        let mut profile = store.create_from_preset(input, None).expect("create");
        let bad = [
            inference_entry("", "localhost", 11434),
            inference_entry("ollama", "", 11434),
            inference_entry("ollama", "a b", 11434),
            inference_entry("ollama", "http://x:11434/path", 11434),
            inference_entry("ollama", "localhost:8000", 11434),
            inference_entry("ollama", "localhost", 0),
        ];
        for entry in bad {
            profile.inference_servers = Some(vec![entry]);
            let err = store.save(&mut profile, None).expect_err("malformed entry must be rejected");
            assert!(err.contains("Invalid inference server entry"), "got: {err}");
        }
    }

    #[test]
    fn test_inference_entry_port_out_of_u16_range_fails_deserialization() {
        // port is u16 on the wire, so an out-of-range port never reaches validation.
        let err = serde_json::from_str::<InferenceServerEntry>(
            r#"{"serverId":"ollama","host":"localhost","port":70000}"#,
        )
        .expect_err("port 70000 must not deserialize");
        assert!(err.to_string().contains("70000") || err.to_string().contains("u16"));
    }

    #[test]
    fn test_create_merges_inference_entries_into_allowed_domains() {
        let tmp = TempDir::new("inference-create");
        let store = tmp.store();

        let mut input = make_input("Opencode");
        input.category = AppCategory::AiAgent;
        input.preset_id = "project-only".to_string();
        input.app_type = AppType::Tui;
        input.working_dir = Some("~/Projects".to_string());
        let entries = vec![
            inference_entry("ollama", "localhost", 11434),
            inference_entry("vllm", "192.168.1.50", 8000),
        ];
        input.inference_servers = Some(entries.clone());

        let profile = store.create_from_preset(input, None).expect("create");
        let domains = &profile.sandbox.network.allowed_domains;
        for rule in ["localhost:11434", "127.0.0.1:11434", "[::1]:11434", "192.168.1.50:8000"] {
            assert!(domains.iter().any(|d| d == rule), "missing rule {rule}");
        }
        for cloud in [
            "api.anthropic.com:443",
            "api.openai.com:443",
            "generativelanguage.googleapis.com:443",
        ] {
            assert!(domains.iter().any(|d| d == cloud), "cloud rule {cloud} must survive");
        }
        assert_eq!(profile.inference_servers, Some(entries));
    }

    #[test]
    fn test_create_replaces_local_offline_loopback_trio() {
        let tmp = TempDir::new("inference-offline");
        let store = tmp.store();

        let mut input = make_input("Offline Agent");
        input.category = AppCategory::AiAgent;
        input.preset_id = "local-offline".to_string();
        input.app_type = AppType::Tui;
        input.working_dir = Some("~/Projects".to_string());
        input.inference_servers = Some(vec![inference_entry("lmstudio", "localhost", 1234)]);

        let profile = store.create_from_preset(input, None).expect("create");
        let domains = &profile.sandbox.network.allowed_domains;
        assert!(
            !domains.iter().any(|d| d == "localhost:8080"),
            "preset loopback rules must be replaced, got {domains:?}"
        );
        assert!(
            !domains.iter().any(|d| d == "localhost:11434"),
            "preset loopback rules must be replaced, got {domains:?}"
        );
        assert_eq!(
            domains.iter().filter(|d| *d == "localhost:1234").count(),
            1,
            "localhost:1234 must appear exactly once"
        );
        assert!(domains.iter().any(|d| d == "127.0.0.1:1234"));
        assert!(domains.iter().any(|d| d == "[::1]:1234"));
    }

    #[test]
    fn test_create_without_inference_entries_leaves_preset_unchanged() {
        let tmp = TempDir::new("inference-none");
        let store = tmp.store();

        let mut input = make_input("Plain Agent");
        input.category = AppCategory::AiAgent;
        input.preset_id = "local-offline".to_string();
        input.app_type = AppType::Tui;
        input.working_dir = Some("~/Projects".to_string());
        input.inference_servers = None;

        let profile = store.create_from_preset(input, None).expect("create");
        assert_eq!(
            profile.sandbox.network.allowed_domains,
            vec!["localhost:11434", "127.0.0.1:1234", "localhost:8080"]
        );
        assert_eq!(profile.inference_servers, None);
    }

    #[test]
    fn test_inference_marker_rejected_on_non_ai_agent() {
        let tmp = TempDir::new("inference-category");
        let store = tmp.store();
        let mut profile = store
            .create_from_preset(make_input("Audacity"), None)
            .expect("create");
        profile.inference_servers = Some(vec![inference_entry("ollama", "localhost", 11434)]);
        let err = store.save(&mut profile, None).expect_err("marker on non-ai-agent must be rejected");
        assert!(err.contains("ai-agent"), "got: {err}");
    }

    #[test]
    fn test_apply_preset_remerges_inference_rules() {
        let tmp = TempDir::new("inference-apply");
        let store = tmp.store();

        let mut input = make_input("Opencode");
        input.category = AppCategory::AiAgent;
        input.preset_id = "local-offline".to_string();
        input.app_type = AppType::Tui;
        input.working_dir = Some("~/Projects".to_string());
        input.inference_servers = Some(vec![
            inference_entry("ollama", "localhost", 11434),
            inference_entry("vllm", "192.168.1.50", 8000),
        ]);

        let created = store.create_from_preset(input, None).expect("create");
        let reset = store
            .apply_preset(&created.id, AppCategory::AiAgent, "project-only", None)
            .expect("apply_preset");
        let domains = &reset.sandbox.network.allowed_domains;
        for rule in ["localhost:11434", "127.0.0.1:11434", "[::1]:11434", "192.168.1.50:8000"] {
            assert!(domains.iter().any(|d| d == rule), "missing rule {rule}, got {domains:?}");
        }
        assert_eq!(reset.inference_servers, created.inference_servers);
    }

    #[test]
    fn test_apply_preset_to_other_category_drops_marker() {
        let tmp = TempDir::new("inference-apply-drop");
        let store = tmp.store();

        let mut input = make_input("Opencode");
        input.category = AppCategory::AiAgent;
        input.preset_id = "project-only".to_string();
        input.app_type = AppType::Tui;
        input.inference_servers = Some(vec![inference_entry("ollama", "localhost", 11434)]);
        let created = store.create_from_preset(input, None).expect("create");

        let reset = store
            .apply_preset(&created.id, AppCategory::CliTool, "connected-tool", None)
            .expect("apply_preset");
        assert_eq!(reset.inference_servers, None);
    }

    #[test]
    fn test_valid_mach_service_enforces_single_trailing_wildcard() {
        assert!(valid_mach_service("com.apple.pasteboard.1"));
        assert!(valid_mach_service("com.vendor.*"));
        assert!(valid_mach_service("org.example.svc_1-beta"));
        assert!(!valid_mach_service(""));
        assert!(!valid_mach_service("*"));
        assert!(!valid_mach_service("com.*.foo"));
        assert!(!valid_mach_service("com.apple.**"));
        assert!(!valid_mach_service("com.apple.foo bar"));
    }

    #[test]
    fn test_write_runtime_only_does_not_overwrite_stored_profile() {
        let tmp = TempDir::new("runtime-only");
        let store = tmp.store();
        let mut p = make_input("TestApp");
        p.command = "/Applications/TestApp.app/Contents/MacOS/TestApp".to_string();
        let mut profile = store.create_from_preset(p, None).unwrap();
        let original_allow_local = profile.sandbox.network.allow_local_binding;

        profile.sandbox.network.allow_local_binding = Some(true);
        store.write_runtime_only(&profile, None).unwrap();

        let stored = store.get(&profile.id).unwrap();
        assert_eq!(stored.sandbox.network.allow_local_binding, original_allow_local);

        let runtime_raw = fs::read_to_string(store.runtime_path(&profile.id).unwrap()).unwrap();
        let runtime_json: serde_json::Value = serde_json::from_str(&runtime_raw).unwrap();
        assert_eq!(
            runtime_json["network"]["allowLocalBinding"],
            serde_json::json!(true)
        );
    }

    #[test]
    fn test_macos_gui_app_data_paths() {
        let app_bundle = macos_gui_app_data_paths(
            "/Applications/Visual Studio Code.app/Contents/MacOS/Electron",
            "VS Code",
            Some("com.microsoft.VSCode"),
        );
        assert_eq!(
            app_bundle,
            vec![
                "~/Library/Application Support/Visual Studio Code",
                "~/Library/Caches/Visual Studio Code",
                "~/Library/Application Support/Visual/Studio Code",
                "~/Library/Caches/Visual/Studio Code",
                "~/Library/Application Support/com.microsoft.VSCode",
                "~/Library/Caches/com.microsoft.VSCode",
                "~/Library/Preferences/com.microsoft.VSCode.plist",
            ]
        );

        // Chrome keeps its real profile under the vendor-nested "Google/Chrome".
        let chrome = macos_gui_app_data_paths(
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "Google Chrome",
            Some("com.google.Chrome"),
        );
        assert!(chrome.contains(&"~/Library/Application Support/Google/Chrome".to_string()));
        assert!(chrome.contains(&"~/Library/Caches/Google/Chrome".to_string()));

        let fallback = macos_gui_app_data_paths("/usr/local/bin/mytool", "My Tool", Some("mytool"));
        assert_eq!(
            fallback,
            vec![
                "~/Library/Application Support/My Tool",
                "~/Library/Caches/My Tool",
                "~/Library/Application Support/My/Tool",
                "~/Library/Caches/My/Tool",
            ]
        );

        let unsafe_names =
            macos_gui_app_data_paths("/usr/local/bin/evil", "../../.ssh", Some("../evil.app"));
        assert!(unsafe_names.is_empty(), "{unsafe_names:?}");
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn test_gui_app_data_grants_darwin_temp_dir() {
        let tmp = TempDir::new("temp-dir-grant");
        let store = tmp.store();
        let mut input = make_input("Chrome");
        input.command = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".to_string();
        let profile = store.create_from_preset(input, None).unwrap();
        let mut cfg = crate::profiles::schema::SandboxRuntimeConfig::default();
        ensure_runtime_app_data_allow_write(&profile, &mut cfg);
        let tmp_dir = std::env::temp_dir()
            .to_string_lossy()
            .trim_end_matches('/')
            .to_string();
        assert!(
            cfg.filesystem
                .allow_write
                .iter()
                .any(|p| entry_path(p) == &tmp_dir),
            "darwin temp dir {tmp_dir} not granted: {:?}",
            cfg.filesystem.allow_write
        );
    }
}

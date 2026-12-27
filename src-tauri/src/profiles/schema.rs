use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AppType {
    Gui,
    Tui,
    Cli,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum AppCategory {
    AiAgent,
    WebBrowser,
    AudioProduction,
    VideoCreative,
    ProductivityChat,
    SystemUtility,
    DesktopUtility,
    CliTool,
    BackgroundService,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ProtectionLevel {
    Strict,
    Balanced,
    Open,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CommandParameter {
    pub flag: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppTarget {
    pub command: String,
    #[serde(default)]
    pub parameters: Vec<CommandParameter>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub working_dir: Option<String>,
    #[serde(default)]
    pub chromium_proxy_hint: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LauncherState {
    #[serde(default)]
    pub installed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PromptsConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub network: bool,
    #[serde(default)]
    pub filesystem: bool,
    #[serde(default)]
    pub muted_network: Vec<String>,
    #[serde(default)]
    pub muted_filesystem: Vec<String>,
    #[serde(default)]
    pub always_allowed_network: Vec<String>,
    #[serde(default)]
    pub always_allowed_filesystem: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CapabilitiesConfig {
    #[serde(default)]
    pub display: bool,
    #[serde(default)]
    pub gpu: bool,
    #[serde(default)]
    pub audio_playback: bool,
    #[serde(default)]
    pub audio_capture: bool,
    #[serde(default)]
    pub video_capture: bool,
    #[serde(default)]
    pub desktop_portals: bool,
    #[serde(default)]
    pub clipboard: bool,
    #[serde(default)]
    pub pty: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct NetworkConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    #[serde(default)]
    pub allowed_domains: Vec<String>,
    #[serde(default)]
    pub denied_domains: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_ports: Option<Vec<u16>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub denied_ports: Option<Vec<u16>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_local_binding: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_all_unix_sockets: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_unix_sockets: Option<Vec<String>>,
    #[serde(
        rename = "allowUnauthenticatedHttpProxy",
        skip_serializing_if = "Option::is_none"
    )]
    pub allow_unauthenticated_http_proxy: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_mach_lookup: Option<Vec<String>>,
}

/// Runtime path entry: plain string, or `{ path, literal: true }` (no glob expansion,
/// no symlink resolution). Untagged so both forms serialize back as authored.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(untagged)]
pub enum FilesystemPathEntry {
    Plain(String),
    Literal { path: String, literal: bool },
}

impl From<String> for FilesystemPathEntry {
    fn from(value: String) -> Self {
        Self::Plain(value)
    }
}

impl From<&str> for FilesystemPathEntry {
    fn from(value: &str) -> Self {
        Self::Plain(value.to_string())
    }
}

pub fn entry_path(entry: &FilesystemPathEntry) -> &str {
    match entry {
        FilesystemPathEntry::Plain(path) => path,
        FilesystemPathEntry::Literal { path, .. } => path,
    }
}

/// Build a `FilesystemPathEntry` for a concrete path (e.g. an app's own data
/// dir or Activity-approved path), wrapping glob metacharacters in `literal: true`
/// so the runtime never expands them into wider grants.
pub fn literal_if_glob(path: &str) -> FilesystemPathEntry {
    if path.chars().any(|c| matches!(c, '?' | '[' | ']' | '{' | '}')) {
        FilesystemPathEntry::Literal {
            path: path.to_string(),
            literal: true,
        }
    } else {
        FilesystemPathEntry::Plain(path.to_string())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FilesystemConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    #[serde(default)]
    pub deny_read: Vec<FilesystemPathEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_read: Option<Vec<FilesystemPathEntry>>,
    #[serde(default)]
    pub allow_write: Vec<FilesystemPathEntry>,
    #[serde(default)]
    pub deny_write: Vec<FilesystemPathEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_git_config: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_devices: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SeccompConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub apply_path: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TelemetryConfig {
    /// Emit file-block events to the Activity log. Default true; false opts out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filesystem: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SandboxRuntimeConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capabilities: Option<CapabilitiesConfig>,
    pub network: NetworkConfig,
    pub filesystem: FilesystemConfig,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub credentials: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seccomp: Option<SeccompConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub telemetry: Option<TelemetryConfig>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_browser_process: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_apple_events: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allow_process_signals: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enable_weaker_network_isolation: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct InferenceServerEntry {
    pub server_id: String,
    pub host: String,
    pub port: u16,
}

/// A backend launched inside this app's sandbox at launch time: a label and its argv.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BackendDecl {
    pub name: String,
    pub command: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppProfile {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub app_type: AppType,
    pub category: AppCategory,
    pub preset_id: String,
    #[serde(default)]
    pub customized: bool,
    /// Custom preset this profile is based on (UI marker; enforced config lives in `sandbox`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_preset_id: Option<String>,
    /// Expert UI mode: reveals technical controls. UI-only, never part of the sandbox config.
    #[serde(default)]
    pub expert_mode: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// App identity (catalog id or discovered app id) for one-profile-per-app enforcement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_id: Option<String>,
    /// UI-only marker for the inference server picker; enforcement rules live
    /// in `network.allowedDomains`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inference_servers: Option<Vec<InferenceServerEntry>>,
    /// Backends launched inside this app's sandbox at launch time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub backends: Vec<BackendDecl>,
    /// Keep the app's real XDG dirs instead of the per-profile app-data redirect:
    /// for apps that must share state with their unsandboxed install. Default false.
    #[serde(default)]
    pub use_host_app_data: bool,
    /// App's own data/config directories (identity): seeded into allowWrite at creation
    /// and used by the UI to protect them from deny rules.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own_data_dirs: Vec<String>,
    /// Absolute copies of `own_data_dirs` (home-expanded at creation), so the UI guard
    /// also matches folder-picker deny entries that come back absolute.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own_data_dirs_resolved: Vec<String>,
    pub target: AppTarget,
    #[serde(default)]
    pub launcher: LauncherState,
    #[serde(default)]
    pub prompts: PromptsConfig,
    pub sandbox: SandboxRuntimeConfig,
}

pub fn validate_profile_id(id: &str) -> Result<(), String> {
    if id.is_empty() || id.len() > 64 {
        return Err("Profile ID must be between 1 and 64 characters".to_string());
    }
    let mut bytes = id.bytes();
    let Some(first) = bytes.next() else {
        return Err("Profile ID cannot be empty".to_string());
    };
    if !matches!(first, b'a'..=b'z' | b'0'..=b'9') {
        return Err(
            "Profile ID must start with a lowercase ASCII letter or digit (a-z, 0-9)".to_string(),
        );
    }
    if !bytes.all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_')) {
        return Err(
            "Profile ID may only contain lowercase letters, digits, '-' and '_'".to_string(),
        );
    }
    Ok(())
}

pub fn slugify_profile_id(name: &str) -> String {
    let mut slug = String::with_capacity(name.len().min(64));
    let mut prev_dash = false;

    for ch in name.chars() {
        if slug.len() >= 64 {
            break;
        }
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }

    let trimmed = slug.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "app".to_string()
    } else {
        trimmed
    }
}

pub fn serialize_parameters(params: &[CommandParameter]) -> Vec<String> {
    let mut args = Vec::new();
    for param in params {
        let flag = param.flag.trim();
        if flag.is_empty() {
            continue;
        }
        args.push(flag.to_string());
        if let Some(val) = param.value.as_deref() {
            let trimmed_val = val.trim();
            if !trimmed_val.is_empty() {
                args.push(trimmed_val.to_string());
            }
        }
    }
    args
}

pub fn sync_profile_invariants(profile: &mut AppProfile) {
    profile.schema_version = 1;
    profile.target.args = serialize_parameters(&profile.target.parameters);

    let allowed_domains = &profile.sandbox.network.allowed_domains;
    profile
        .prompts
        .always_allowed_network
        .retain(|entry| allowed_domains.iter().any(|d| d == entry));

    let allow_write = &profile.sandbox.filesystem.allow_write;
    let allow_read = profile.sandbox.filesystem.allow_read.as_deref().unwrap_or(&[]);
    profile
        .prompts
        .always_allowed_filesystem
        .retain(|entry| {
            allow_write.iter().any(|p| entry_path(p) == entry)
                || allow_read.iter().any(|p| entry_path(p) == entry)
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_profile() -> AppProfile {
        AppProfile {
            schema_version: 99,
            id: "opencode-agent".to_string(),
            name: "OpenCode".to_string(),
            app_type: AppType::Tui,
            category: AppCategory::AiAgent,
            preset_id: "project-only".to_string(),
            customized: false,
            custom_preset_id: None,
            expert_mode: false,
            inference_servers: None,
            backends: vec![],
            own_data_dirs: vec![],
            own_data_dirs_resolved: vec![],
            use_host_app_data: false,
            icon: None,
            app_id: None,
            target: AppTarget {
                command: "/usr/bin/opencode".to_string(),
                parameters: vec![
                    CommandParameter {
                        flag: "--port".to_string(),
                        value: Some("8080".to_string()),
                    },
                    CommandParameter {
                        flag: "--verbose".to_string(),
                        value: None,
                    },
                ],
                args: vec![],
                working_dir: Some("~/Projects".to_string()),
                chromium_proxy_hint: false,
            },
            launcher: LauncherState::default(),
            prompts: PromptsConfig {
                enabled: true,
                network: true,
                filesystem: false,
                muted_network: vec![],
                muted_filesystem: vec![],
                always_allowed_network: vec![
                    "api.openai.com:443".to_string(),
                    "removed.example.com:443".to_string(),
                ],
                always_allowed_filesystem: vec![
                    "~/Projects".to_string(),
                    "~/Secret".to_string(),
                ],
            },
            sandbox: SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    pty: true,
                    ..Default::default()
                }),
                network: NetworkConfig {
                    allowed_domains: vec!["api.openai.com:443".to_string()],
                    denied_domains: vec![],
                    ..Default::default()
                },
                filesystem: FilesystemConfig {
                    deny_read: vec!["~/.ssh".into()],
                    allow_write: vec!["~/Projects".into()],
                    deny_write: vec![".env".into()],
                    ..Default::default()
                },
                credentials: None,
                seccomp: None,
                ..Default::default()
            },
        }
    }

    #[test]
    fn test_validate_profile_id_accepts_valid_and_rejects_traversal() {
        assert!(validate_profile_id("opencode-agent").is_ok());
        assert!(validate_profile_id("app_1").is_ok());
        assert!(validate_profile_id("0tool").is_ok());

        assert!(validate_profile_id("").is_err());
        assert!(validate_profile_id("../etc").is_err());
        assert!(validate_profile_id("My App").is_err());
        assert!(validate_profile_id("a/b").is_err());
        assert!(validate_profile_id("-leading-dash").is_err());
        assert!(validate_profile_id(&"a".repeat(65)).is_err());
    }

    #[test]
    fn test_slugify_profile_id() {
        assert_eq!(slugify_profile_id("Audacity Studio!"), "audacity-studio");
        assert_eq!(slugify_profile_id("  ---  "), "app");
        assert_eq!(slugify_profile_id(""), "app");
        assert_eq!(slugify_profile_id("Claude_Code 2.0"), "claude-code-2-0");
    }

    #[test]
    fn test_serialize_parameters() {
        let params = vec![
            CommandParameter {
                flag: " --port ".to_string(),
                value: Some(" 8080 ".to_string()),
            },
            CommandParameter {
                flag: "--verbose".to_string(),
                value: None,
            },
            CommandParameter {
                flag: "   ".to_string(),
                value: Some("ignored".to_string()),
            },
            CommandParameter {
                flag: "--empty-val".to_string(),
                value: Some("   ".to_string()),
            },
        ];
        assert_eq!(
            serialize_parameters(&params),
            vec!["--port", "8080", "--verbose", "--empty-val"]
        );
    }

    #[test]
    fn test_sync_profile_invariants_prunes_orphaned_prompt_allows() {
        let mut profile = sample_profile();
        sync_profile_invariants(&mut profile);

        assert_eq!(profile.schema_version, 1);
        assert_eq!(profile.target.args, vec!["--port", "8080", "--verbose"]);
        assert_eq!(
            profile.prompts.always_allowed_network,
            vec!["api.openai.com:443"]
        );
        assert_eq!(profile.prompts.always_allowed_filesystem, vec!["~/Projects"]);
    }

    #[test]
    fn test_backends_round_trip_and_default_empty() {
        let mut profile = sample_profile();
        profile.backends = vec![BackendDecl {
            name: "relay".to_string(),
            command: vec!["browse".to_string(), "serve".to_string()],
        }];
        let json = serde_json::to_value(&profile).unwrap();
        assert!(json.as_object().unwrap().contains_key("backends"));
        let back: AppProfile = serde_json::from_value(json).unwrap();
        assert_eq!(back.backends, profile.backends);

        // A profile saved before backends existed (no key) deserializes to empty.
        let mut without = serde_json::to_value(&profile).unwrap();
        without.as_object_mut().unwrap().remove("backends");
        let old: AppProfile = serde_json::from_value(without).unwrap();
        assert!(old.backends.is_empty());
    }

    #[test]
    fn test_sandbox_runtime_config_omits_none_fields() {
        let profile = sample_profile();
        let json = serde_json::to_value(&profile.sandbox).expect("should serialize");
        let obj = json.as_object().expect("must be object");

        assert!(!obj.contains_key("credentials"));
        assert!(!obj.contains_key("seccomp"));
        assert!(!obj.contains_key("telemetry"));
        let net = obj["network"].as_object().unwrap();
        assert!(!net.contains_key("disabled"));
        assert!(!net.contains_key("allowedPorts"));
        let fs = obj["filesystem"].as_object().unwrap();
        assert!(!fs.contains_key("disabled"));
        assert!(!fs.contains_key("allowRead"));
    }

    #[test]
    fn test_expert_mode_defaults_to_false() {
        let mut p = sample_profile();
        p.expert_mode = true;
        let mut json = serde_json::to_value(&p).unwrap();
        json.as_object_mut().unwrap().remove("expertMode"); // old profile shape
        let back: AppProfile = serde_json::from_value(json).unwrap();
        assert!(!back.expert_mode);
    }

    #[test]
    fn test_literal_entry_roundtrip() {
        let mut p = sample_profile();
        p.sandbox.filesystem.allow_write
            .push(FilesystemPathEntry::Literal { path: "~/.ssh".into(), literal: true });
        let json = serde_json::to_value(&p).unwrap();
        assert_eq!(
            json["sandbox"]["filesystem"]["allowWrite"][1],
            serde_json::json!({"path": "~/.ssh", "literal": true})
        );
        assert_eq!(serde_json::from_value::<AppProfile>(json).unwrap(), p);
    }

    #[test]
    fn test_invariants_keep_literal_write_prompts() {
        let mut p = sample_profile();
        p.sandbox.filesystem.allow_write
            .push(FilesystemPathEntry::Literal { path: "~/x".into(), literal: true });
        p.prompts.always_allowed_filesystem = vec!["~/x".into(), "/nope".into()];
        sync_profile_invariants(&mut p);
        assert_eq!(p.prompts.always_allowed_filesystem, vec!["~/x".to_string()]);
    }

    #[test]
    fn test_allow_git_config_roundtrip() {
        let mut p = sample_profile();
        p.sandbox.filesystem.allow_git_config = Some(true);
        let json = serde_json::to_value(&p).unwrap();
        assert_eq!(
            json["sandbox"]["filesystem"]["allowGitConfig"],
            serde_json::json!(true)
        );
        assert_eq!(serde_json::from_value::<AppProfile>(json).unwrap(), p);
    }

    #[test]
    fn test_telemetry_filesystem_roundtrip() {
        let mut p = sample_profile();
        p.sandbox.telemetry = Some(TelemetryConfig { filesystem: Some(false) });
        let json = serde_json::to_value(&p).unwrap();
        assert_eq!(
            json["sandbox"]["telemetry"]["filesystem"],
            serde_json::json!(false)
        );
        assert_eq!(serde_json::from_value::<AppProfile>(json).unwrap(), p);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn test_app_data_write_skipped_when_disabled() {
        let profile = sample_profile();
        let mut cfg = SandboxRuntimeConfig::default();
        cfg.filesystem.disabled = Some(true);
        crate::profiles::store::ensure_runtime_app_data_allow_write(&profile, &mut cfg);
        assert!(cfg.filesystem.allow_write.is_empty());
    }
}

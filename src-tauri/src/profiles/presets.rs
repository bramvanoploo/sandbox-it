use serde::Serialize;

use super::schema::{
    AppCategory, AppType, CapabilitiesConfig, FilesystemConfig, FilesystemPathEntry,
    InferenceServerEntry, NetworkConfig, ProtectionLevel, SandboxRuntimeConfig,
};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PresetDefinition {
    pub id: String,
    pub label: String,
    pub summary: String,
    pub protection_level: ProtectionLevel,
    pub recommended: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CategoryDefinition {
    pub id: AppCategory,
    pub label: String,
    pub description: String,
    pub default_app_type: AppType,
    pub folder_prompt_label: String,
    pub default_folders: Vec<String>,
    pub presets: Vec<PresetDefinition>,
}

const BASELINE_DENY_READ: &[&str] = &[
    "~/.ssh",
    "~/.aws",
    "~/.gnupg",
    "~/.config/gcloud",
    "~/.kube",
];
const BASELINE_DENY_WRITE: &[&str] = &[".env"];

fn preset(
    id: &str,
    label: &str,
    summary: &str,
    protection_level: ProtectionLevel,
    recommended: bool,
) -> PresetDefinition {
    PresetDefinition {
        id: id.to_string(),
        label: label.to_string(),
        summary: summary.to_string(),
        protection_level,
        recommended,
    }
}

pub(crate) fn push_unique(list: &mut Vec<String>, item: &str) {
    let trimmed = item.trim();
    if !trimmed.is_empty() && !list.iter().any(|existing| existing == trimmed) {
        list.push(trimmed.to_string());
    }
}

fn is_loopback_host(host: &str) -> bool {
    matches!(host, "localhost" | "127.0.0.1" | "::1")
}

/// Allow rules for one inference entry; loopback covers all three forms.
/// The runtime parser requires brackets for IPv6 + port (`[::1]:P`).
pub fn inference_rules(entry: &InferenceServerEntry) -> Vec<String> {
    if is_loopback_host(&entry.host) {
        vec![
            format!("localhost:{}", entry.port),
            format!("127.0.0.1:{}", entry.port),
            format!("[::1]:{}", entry.port),
        ]
    } else {
        vec![format!("{}:{}", entry.host, entry.port)]
    }
}

/// Drops allowed rules pointing at loopback hosts (any port).
pub fn strip_loopback_rules(network: &mut NetworkConfig) {
    network.allowed_domains.retain(|rule| {
        !rule.starts_with("localhost:")
            && !rule.starts_with("127.0.0.1:")
            && !rule.starts_with("[::1]:")
            && !rule.starts_with("::1")
    });
}

fn base_filesystem(primary_folders: &[&str], include_primary: bool) -> FilesystemConfig {
    let mut allow_write = Vec::new();
    if include_primary {
        for folder in primary_folders {
            push_unique(&mut allow_write, folder);
        }
    }
    push_unique(&mut allow_write, "/tmp");

    FilesystemConfig {
        disabled: None,
        deny_read: BASELINE_DENY_READ
            .iter()
            .map(|s| FilesystemPathEntry::Plain((*s).to_string()))
            .collect(),
        allow_read: None,
        allow_write: allow_write.into_iter().map(FilesystemPathEntry::Plain).collect(),
        deny_write: BASELINE_DENY_WRITE
            .iter()
            .map(|s| FilesystemPathEntry::Plain((*s).to_string()))
            .collect(),
        allow_git_config: None,
        allow_devices: None,
    }
}

fn open_internet_network() -> NetworkConfig {
    NetworkConfig {
        disabled: Some(true),
        allowed_domains: vec![],
        denied_domains: vec![],
        ..Default::default()
    }
}

fn offline_network() -> NetworkConfig {
    NetworkConfig {
        disabled: None,
        allowed_domains: vec![],
        denied_domains: vec![],
        ..Default::default()
    }
}

fn allowlist_network(domains: &[&str], allow_local_binding: Option<bool>) -> NetworkConfig {
    NetworkConfig {
        disabled: None,
        allowed_domains: domains.iter().map(|d| (*d).to_string()).collect(),
        denied_domains: vec![],
        allow_local_binding,
        ..Default::default()
    }
}

pub fn list_categories() -> Vec<CategoryDefinition> {
    vec![
        CategoryDefinition {
            id: AppCategory::AiAgent,
            label: "AI Agent / Coding Assistant".to_string(),
            description: "AI coding assistants, agentic apps, and IDEs working inside a project folder.".to_string(),
            default_app_type: AppType::Tui,
            folder_prompt_label: "Project / Workspace folder".to_string(),
            default_folders: vec!["~/Projects".to_string()],
            presets: vec![
                preset(
                    "project-only",
                    "Project Only",
                    "Can edit your chosen project folder and talk to major AI APIs; protects SSH & cloud keys.",
                    ProtectionLevel::Strict,
                    true,
                ),
                preset(
                    "local-offline",
                    "Local / Offline AI",
                    "Can edit your chosen project folder and connect only to local model servers on localhost.",
                    ProtectionLevel::Strict,
                    false,
                ),
                preset(
                    "full-dev",
                    "Full Dev Environment",
                    "Can edit your project folder and reach AI APIs plus npm, PyPI, crates.io, and GitHub.",
                    ProtectionLevel::Balanced,
                    false,
                ),
            ],
        },
        CategoryDefinition {
            id: AppCategory::WebBrowser,
            label: "Web Browser".to_string(),
            description: "Desktop browsers isolated from personal files and credentials.".to_string(),
            default_app_type: AppType::Gui,
            folder_prompt_label: "Downloads folder".to_string(),
            default_folders: vec!["~/Downloads".to_string()],
            presets: vec![
                preset(
                    "safe-browsing",
                    "Safe Browsing",
                    "Full web access and Downloads folder; blocks personal home folders, mic, and camera.",
                    ProtectionLevel::Balanced,
                    true,
                ),
                preset(
                    "meetings-ready",
                    "Meetings & Calls Ready",
                    "Same file protection as Safe Browsing, plus microphone and webcam access for calls.",
                    ProtectionLevel::Open,
                    false,
                ),
                preset(
                    "offline-browsing",
                    "Offline Browsing",
                    "No internet access; Downloads folder writable; mic, camera, and personal home folders blocked.",
                    ProtectionLevel::Strict,
                    false,
                ),
                preset(
                    "mic-only-browsing",
                    "Calls, Mic Only",
                    "Open internet and microphone for calls, but no camera; personal home folders blocked.",
                    ProtectionLevel::Balanced,
                    false,
                ),
            ],
        },
        CategoryDefinition {
            id: AppCategory::AudioProduction,
            label: "Audio / Music Production".to_string(),
            description: "DAWs and audio tools — audio input and output hardware always stay enabled.".to_string(),
            default_app_type: AppType::Gui,
            folder_prompt_label: "Audio / Music projects folder".to_string(),
            default_folders: vec!["~/Music".to_string()],
            presets: vec![
                preset(
                    "offline-studio",
                    "Offline Studio",
                    "Full mic and speaker access plus your Music folder, with no internet access.",
                    ProtectionLevel::Strict,
                    true,
                ),
                preset(
                    "connected-studio",
                    "Connected Studio",
                    "Full mic and speaker access, Music folder, and internet for plugins and updates.",
                    ProtectionLevel::Balanced,
                    false,
                ),
            ],
        },
        CategoryDefinition {
            id: AppCategory::VideoCreative,
            label: "Video / Creative Studio".to_string(),
            description: "Video editors, OBS, Blender, and graphics apps needing GPU, camera, and mic.".to_string(),
            default_app_type: AppType::Gui,
            folder_prompt_label: "Media / Project folder".to_string(),
            default_folders: vec!["~/Videos".to_string(), "~/Pictures".to_string()],
            presets: vec![
                preset(
                    "offline-studio",
                    "Offline Studio",
                    "Full GPU, camera, mic, and media folders, with no internet access.",
                    ProtectionLevel::Strict,
                    true,
                ),
                preset(
                    "streaming-cloud",
                    "Streaming & Cloud",
                    "Full GPU, camera, mic, media folders, and open internet for streaming or uploads.",
                    ProtectionLevel::Balanced,
                    false,
                ),
            ],
        },
        CategoryDefinition {
            id: AppCategory::ProductivityChat,
            label: "Productivity, Chat & Office".to_string(),
            description: "Note apps, office suites, and messaging apps.".to_string(),
            default_app_type: AppType::Gui,
            folder_prompt_label: "Documents / Vault folder".to_string(),
            default_folders: vec!["~/Documents".to_string()],
            presets: vec![
                preset(
                    "documents-offline",
                    "Documents Only (Offline)",
                    "Can read and edit your chosen Documents folder with no internet, mic, or camera.",
                    ProtectionLevel::Strict,
                    false,
                ),
                preset(
                    "connected-app",
                    "Connected App",
                    "Can access your chosen folder, Downloads, and the internet; no mic or camera.",
                    ProtectionLevel::Balanced,
                    true,
                ),
                preset(
                    "calls-ready",
                    "Calls & Screen Share Ready",
                    "Connected App plus microphone and camera for voice or video meetings.",
                    ProtectionLevel::Open,
                    false,
                ),
            ],
        },
        CategoryDefinition {
            id: AppCategory::SystemUtility,
            label: "System & Hardware Utility".to_string(),
            description: "Disk managers, system monitors, file managers, and hardware/settings utilities.".to_string(),
            default_app_type: AppType::Gui,
            folder_prompt_label: "Allowed folder (optional)".to_string(),
            default_folders: vec!["~/Documents".to_string()],
            presets: vec![
                preset(
                    "read-only-inspector",
                    "Read-Only Inspector",
                    "View system or hardware info safely; writes only to /tmp, with no internet access.",
                    ProtectionLevel::Strict,
                    true,
                ),
                preset(
                    "local-utility",
                    "Local Utility",
                    "Can edit your chosen folder and /tmp, with no internet access.",
                    ProtectionLevel::Balanced,
                    false,
                ),
            ],
        },
        CategoryDefinition {
            id: AppCategory::DesktopUtility,
            label: "General Desktop Utility".to_string(),
            description: "Calculators, PDF/image viewers, text editors, and everyday desktop tools.".to_string(),
            default_app_type: AppType::Gui,
            folder_prompt_label: "Working folder".to_string(),
            default_folders: vec!["~/Documents".to_string()],
            presets: vec![
                preset(
                    "offline-app",
                    "Offline App",
                    "Runs offline with reads allowed and writes limited to /tmp.",
                    ProtectionLevel::Strict,
                    true,
                ),
                preset(
                    "connected-app",
                    "Connected App",
                    "Can edit your chosen folder and reach the internet while hiding personal keys.",
                    ProtectionLevel::Balanced,
                    false,
                ),
            ],
        },
        CategoryDefinition {
            id: AppCategory::CliTool,
            label: "Command-Line Tool / Script".to_string(),
            description: "Terminal utilities and scripts without GUI, audio, camera, or GPU hardware.".to_string(),
            default_app_type: AppType::Cli,
            folder_prompt_label: "Working folder".to_string(),
            default_folders: vec!["~/Projects".to_string()],
            presets: vec![
                preset(
                    "offline-readonly",
                    "Offline Read-Only",
                    "Can read files and write only to /tmp, with no internet access.",
                    ProtectionLevel::Strict,
                    true,
                ),
                preset(
                    "offline-readwrite",
                    "Offline Read / Write",
                    "Can read and edit your chosen working folder and /tmp, with no internet access.",
                    ProtectionLevel::Strict,
                    false,
                ),
                preset(
                    "connected-tool",
                    "Connected Tool",
                    "Can read and edit your chosen working folder and reach the internet.",
                    ProtectionLevel::Balanced,
                    false,
                ),
            ],
        },
        CategoryDefinition {
            id: AppCategory::BackgroundService,
            label: "Background Service / MCP Server".to_string(),
            description: "Headless background tools and local MCP servers with no display or hardware access.".to_string(),
            default_app_type: AppType::Cli,
            folder_prompt_label: "Data / Working folder".to_string(),
            default_folders: vec!["~/Projects".to_string()],
            presets: vec![
                preset(
                    "localhost-only",
                    "Localhost Only",
                    "Can access its working folder and bind or talk on localhost only; no internet.",
                    ProtectionLevel::Strict,
                    true,
                ),
                preset(
                    "api-connected",
                    "Connected Service",
                    "Working folder plus open internet for APIs and updates; no display or hardware access.",
                    ProtectionLevel::Open,
                    false,
                ),
            ],
        },
    ]
}

fn resolved_folder<'a>(working_dir: Option<&'a str>, fallback: &'a str) -> &'a str {
    match working_dir {
        Some(dir) if !dir.trim().is_empty() => dir.trim(),
        _ => fallback,
    }
}

fn ai_agent_capabilities(app_type: AppType) -> CapabilitiesConfig {
    match app_type {
        AppType::Gui => CapabilitiesConfig {
            display: true,
            gpu: true,
            desktop_portals: true,
            clipboard: true,
            pty: true,
            ..Default::default()
        },
        AppType::Tui | AppType::Cli => CapabilitiesConfig {
            pty: true,
            ..Default::default()
        },
    }
}

pub fn build_preset_sandbox(
    category: AppCategory,
    preset_id: &str,
    app_type: AppType,
    working_dir: Option<&str>,
) -> Result<SandboxRuntimeConfig, String> {
    match (category, preset_id) {
        (AppCategory::AiAgent, "project-only") => {
            let folder = resolved_folder(working_dir, "~/Projects");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(ai_agent_capabilities(app_type)),
                network: allowlist_network(
                    &[
                        "api.anthropic.com:443",
                        "api.openai.com:443",
                        "generativelanguage.googleapis.com:443",
                        "openrouter.ai:443",
                        "chatgpt.com:443",
                        "api.githubcopilot.com:443",
                    ],
                    None,
                ),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }
        (AppCategory::AiAgent, "local-offline") => {
            let folder = resolved_folder(working_dir, "~/Projects");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(ai_agent_capabilities(app_type)),
                network: allowlist_network(
                    &["localhost:11434", "127.0.0.1:1234", "localhost:8080"],
                    None,
                ),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }
        (AppCategory::AiAgent, "full-dev") => {
            let folder = resolved_folder(working_dir, "~/Projects");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(ai_agent_capabilities(app_type)),
                network: allowlist_network(
                    &[
                        "api.anthropic.com:443",
                        "api.openai.com:443",
                        "generativelanguage.googleapis.com:443",
                        "openrouter.ai:443",
                        "chatgpt.com:443",
                        "api.githubcopilot.com:443",
                        "registry.npmjs.org:443",
                        "pypi.org:443",
                        "crates.io:443",
                        "github.com:443",
                    ],
                    None,
                ),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }

        (AppCategory::WebBrowser, "safe-browsing") => {
            let folder = resolved_folder(working_dir, "~/Downloads");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    audio_playback: true,
                    desktop_portals: true,
                    clipboard: true,
                    ..Default::default()
                }),
                network: open_internet_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                allow_browser_process: if cfg!(target_os = "macos") {
                    Some(true)
                } else {
                    None
                },
                ..Default::default()
            })
        }
        (AppCategory::WebBrowser, "meetings-ready") => {
            let folder = resolved_folder(working_dir, "~/Downloads");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    audio_playback: true,
                    audio_capture: true,
                    video_capture: true,
                    desktop_portals: true,
                    clipboard: true,
                    ..Default::default()
                }),
                network: open_internet_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                allow_browser_process: if cfg!(target_os = "macos") {
                    Some(true)
                } else {
                    None
                },
                ..Default::default()
            })
        }
        (AppCategory::WebBrowser, "offline-browsing") => {
            let folder = resolved_folder(working_dir, "~/Downloads");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    audio_playback: true,
                    desktop_portals: true,
                    clipboard: true,
                    ..Default::default()
                }),
                network: offline_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                allow_browser_process: if cfg!(target_os = "macos") {
                    Some(true)
                } else {
                    None
                },
                ..Default::default()
            })
        }
        (AppCategory::WebBrowser, "mic-only-browsing") => {
            let folder = resolved_folder(working_dir, "~/Downloads");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    audio_playback: true,
                    audio_capture: true,
                    desktop_portals: true,
                    clipboard: true,
                    ..Default::default()
                }),
                network: open_internet_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                allow_browser_process: if cfg!(target_os = "macos") {
                    Some(true)
                } else {
                    None
                },
                ..Default::default()
            })
        }

        (AppCategory::AudioProduction, "offline-studio") => {
            let folder = resolved_folder(working_dir, "~/Music");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    audio_playback: true,
                    audio_capture: true,
                    desktop_portals: true,
                    ..Default::default()
                }),
                network: offline_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }
        (AppCategory::AudioProduction, "connected-studio") => {
            let folder = resolved_folder(working_dir, "~/Music");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    audio_playback: true,
                    audio_capture: true,
                    desktop_portals: true,
                    ..Default::default()
                }),
                network: open_internet_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }

        (AppCategory::VideoCreative, "offline-studio") => {
            let fs = match working_dir {
                Some(dir) if !dir.trim().is_empty() => base_filesystem(&[dir.trim()], true),
                _ => base_filesystem(&["~/Videos", "~/Pictures"], true),
            };
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    audio_playback: true,
                    audio_capture: true,
                    video_capture: true,
                    desktop_portals: true,
                    ..Default::default()
                }),
                network: offline_network(),
                filesystem: fs,
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }
        (AppCategory::VideoCreative, "streaming-cloud") => {
            let fs = match working_dir {
                Some(dir) if !dir.trim().is_empty() => base_filesystem(&[dir.trim()], true),
                _ => base_filesystem(&["~/Videos", "~/Pictures"], true),
            };
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    audio_playback: true,
                    audio_capture: true,
                    video_capture: true,
                    desktop_portals: true,
                    ..Default::default()
                }),
                network: open_internet_network(),
                filesystem: fs,
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }

        (AppCategory::ProductivityChat, "documents-offline") => {
            let folder = resolved_folder(working_dir, "~/Documents");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    audio_playback: true,
                    desktop_portals: true,
                    clipboard: true,
                    ..Default::default()
                }),
                network: offline_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }
        (AppCategory::ProductivityChat, "connected-app") => {
            let folder = resolved_folder(working_dir, "~/Documents");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    audio_playback: true,
                    desktop_portals: true,
                    clipboard: true,
                    ..Default::default()
                }),
                network: open_internet_network(),
                filesystem: base_filesystem(&[folder, "~/Downloads"], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }
        (AppCategory::ProductivityChat, "calls-ready") => {
            let folder = resolved_folder(working_dir, "~/Documents");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    audio_playback: true,
                    audio_capture: true,
                    video_capture: true,
                    desktop_portals: true,
                    clipboard: true,
                    ..Default::default()
                }),
                network: open_internet_network(),
                filesystem: base_filesystem(&[folder, "~/Downloads"], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }

        (AppCategory::SystemUtility, "read-only-inspector") => Ok(SandboxRuntimeConfig {
            capabilities: Some(CapabilitiesConfig {
                display: true,
                gpu: true,
                desktop_portals: true,
                ..Default::default()
            }),
            network: offline_network(),
            filesystem: base_filesystem(&[], false),
            credentials: None,
            seccomp: None,
            ..Default::default()
        }),
        (AppCategory::SystemUtility, "local-utility") => {
            let folder = resolved_folder(working_dir, "~/Documents");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    desktop_portals: true,
                    clipboard: true,
                    ..Default::default()
                }),
                network: offline_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }

        (AppCategory::DesktopUtility, "offline-app") => Ok(SandboxRuntimeConfig {
            capabilities: Some(CapabilitiesConfig {
                display: true,
                gpu: true,
                desktop_portals: true,
                clipboard: true,
                ..Default::default()
            }),
            network: offline_network(),
            filesystem: base_filesystem(&[], false),
            credentials: None,
            seccomp: None,
            ..Default::default()
        }),
        (AppCategory::DesktopUtility, "connected-app") => {
            let folder = resolved_folder(working_dir, "~/Documents");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    display: true,
                    gpu: true,
                    desktop_portals: true,
                    clipboard: true,
                    ..Default::default()
                }),
                network: open_internet_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }

        (AppCategory::CliTool, "offline-readonly") => Ok(SandboxRuntimeConfig {
            capabilities: Some(CapabilitiesConfig {
                pty: true,
                ..Default::default()
            }),
            network: offline_network(),
            filesystem: base_filesystem(&[], false),
            credentials: None,
            seccomp: None,
            ..Default::default()
        }),
        (AppCategory::CliTool, "offline-readwrite") => {
            let folder = resolved_folder(working_dir, "~/Projects");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    pty: true,
                    ..Default::default()
                }),
                network: offline_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }
        (AppCategory::CliTool, "connected-tool") => {
            let folder = resolved_folder(working_dir, "~/Projects");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig {
                    pty: true,
                    ..Default::default()
                }),
                network: open_internet_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }

        (AppCategory::BackgroundService, "localhost-only") => {
            let folder = resolved_folder(working_dir, "~/Projects");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig::default()),
                network: allowlist_network(&["localhost", "127.0.0.1"], Some(true)),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }
        (AppCategory::BackgroundService, "api-connected") => {
            let folder = resolved_folder(working_dir, "~/Projects");
            Ok(SandboxRuntimeConfig {
                capabilities: Some(CapabilitiesConfig::default()),
                network: open_internet_network(),
                filesystem: base_filesystem(&[folder], true),
                credentials: None,
                seccomp: None,
                ..Default::default()
            })
        }

        _ => Err(format!(
            "Unknown preset '{preset_id}' for category '{category:?}'"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::super::schema::entry_path;
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::process::Command;
    use std::time::{SystemTime, UNIX_EPOCH};

    const UNIVERSAL_DENY_READ: &[&str] = &[
        "~/.ssh",
        "~/.aws",
        "~/.gnupg",
        "~/.config/gcloud",
        "~/.kube",
    ];

    fn all_presets_for(cat: AppCategory) -> Vec<PresetDefinition> {
        list_categories()
            .into_iter()
            .find(|c| c.id == cat)
            .expect("category should exist")
            .presets
    }

    #[test]
    fn test_all_categories_have_valid_presets() {
        let categories = list_categories();
        assert_eq!(categories.len(), 9);

        let mut total_presets = 0;
        for cat in &categories {
            assert!(
                (2..=4).contains(&cat.presets.len()),
                "category {:?} must have 2-4 presets",
                cat.id
            );
            let rec_count = cat.presets.iter().filter(|p| p.recommended).count();
            assert_eq!(
                rec_count, 1,
                "category {:?} must have exactly 1 recommended preset",
                cat.id
            );
            for preset in &cat.presets {
                let cfg = build_preset_sandbox(
                    cat.id,
                    &preset.id,
                    cat.default_app_type,
                    Some("~/CustomDir"),
                )
                .expect("preset build should succeed");
                assert!(cfg.capabilities.is_some());
                total_presets += 1;
            }
        }
        assert_eq!(total_presets, 23);
    }

    #[test]
    fn test_ai_agent_capabilities_adapt_to_gui_vs_tui() {
        for preset in all_presets_for(AppCategory::AiAgent) {
            let gui_cfg = build_preset_sandbox(
                AppCategory::AiAgent,
                &preset.id,
                AppType::Gui,
                None,
            )
            .expect("gui ai-agent preset should build");
            let gui_caps = gui_cfg.capabilities.expect("capabilities required");
            assert!(gui_caps.display, "display must be enabled for GUI {}", preset.id);
            assert!(gui_caps.gpu, "gpu must be enabled for GUI {}", preset.id);
            assert!(
                gui_caps.desktop_portals,
                "desktop_portals must be enabled for GUI {}",
                preset.id
            );
            assert!(
                gui_caps.clipboard,
                "clipboard must be enabled for GUI {}",
                preset.id
            );
            assert!(gui_caps.pty, "pty must stay enabled for GUI {}", preset.id);

            let tui_cfg = build_preset_sandbox(
                AppCategory::AiAgent,
                &preset.id,
                AppType::Tui,
                None,
            )
            .expect("tui ai-agent preset should build");
            let tui_caps = tui_cfg.capabilities.expect("capabilities required");
            assert!(tui_caps.pty);
            assert!(!tui_caps.display);
            assert!(!tui_caps.gpu);
            assert!(!tui_caps.desktop_portals);
            assert!(!tui_caps.clipboard);
        }
    }

    #[test]
    fn test_audio_production_never_blocks_audio_hardware() {
        for preset in all_presets_for(AppCategory::AudioProduction) {
            let cfg = build_preset_sandbox(
                AppCategory::AudioProduction,
                &preset.id,
                AppType::Gui,
                None,
            )
            .expect("audio preset should build");
            let caps = cfg.capabilities.expect("capabilities required");
            assert!(
                caps.audio_playback,
                "audioPlayback must stay enabled in {}",
                preset.id
            );
            assert!(
                caps.audio_capture,
                "audioCapture must stay enabled in {}",
                preset.id
            );
        }
    }

    #[test]
    fn test_cli_tool_disables_all_gui_and_media_hardware() {
        for preset in all_presets_for(AppCategory::CliTool) {
            let cfg = build_preset_sandbox(AppCategory::CliTool, &preset.id, AppType::Cli, None)
                .expect("cli preset should build");
            let caps = cfg.capabilities.expect("capabilities required");
            assert!(caps.pty);
            assert!(!caps.display);
            assert!(!caps.gpu);
            assert!(!caps.audio_playback);
            assert!(!caps.audio_capture);
            assert!(!caps.video_capture);
            assert!(!caps.desktop_portals);
            assert!(!caps.clipboard);
        }
    }

    #[test]
    fn test_background_service_disables_all_capabilities() {
        for preset in all_presets_for(AppCategory::BackgroundService) {
            let cfg = build_preset_sandbox(
                AppCategory::BackgroundService,
                &preset.id,
                AppType::Cli,
                None,
            )
            .expect("service preset should build");
            let caps = cfg.capabilities.expect("capabilities required");
            assert_eq!(caps, CapabilitiesConfig::default());
        }
    }

    #[test]
    fn test_universal_credential_guardrails_present_on_all_presets() {
        for cat in list_categories() {
            for preset in cat.presets {
                let cfg =
                    build_preset_sandbox(cat.id, &preset.id, cat.default_app_type, None).unwrap();
                for path in UNIVERSAL_DENY_READ {
                    assert!(
                        cfg.filesystem.deny_read.iter().any(|p| entry_path(p) == *path),
                        "missing {path} in denyRead for {:?}/{}",
                        cat.id,
                        preset.id
                    );
                }
                assert!(
                    cfg.filesystem.deny_write.iter().any(|p| entry_path(p) == ".env"),
                    "missing .env in denyWrite for {:?}/{}",
                    cat.id,
                    preset.id
                );
            }
        }
    }

    #[test]
    fn test_open_internet_presets_use_network_disabled_true() {
        let open_internet_cases = [
            (AppCategory::WebBrowser, "safe-browsing", AppType::Gui),
            (AppCategory::WebBrowser, "meetings-ready", AppType::Gui),
            (AppCategory::WebBrowser, "mic-only-browsing", AppType::Gui),
            (AppCategory::AudioProduction, "connected-studio", AppType::Gui),
            (AppCategory::VideoCreative, "streaming-cloud", AppType::Gui),
            (AppCategory::ProductivityChat, "connected-app", AppType::Gui),
            (AppCategory::ProductivityChat, "calls-ready", AppType::Gui),
            (AppCategory::DesktopUtility, "connected-app", AppType::Gui),
            (AppCategory::CliTool, "connected-tool", AppType::Cli),
            (AppCategory::BackgroundService, "api-connected", AppType::Cli),
        ];

        for (cat, preset_id, app_type) in open_internet_cases {
            let cfg = build_preset_sandbox(cat, preset_id, app_type, None).unwrap();
            assert_eq!(
                cfg.network.disabled,
                Some(true),
                "{cat:?}/{preset_id} must use network.disabled = true"
            );
            assert!(cfg.network.allowed_domains.is_empty());
        }

        for cat in list_categories() {
            for preset in cat.presets {
                let cfg =
                    build_preset_sandbox(cat.id, &preset.id, cat.default_app_type, None).unwrap();
                assert!(
                    !cfg.network
                        .allowed_domains
                        .iter()
                        .any(|d| d == "*" || d.starts_with("*:")),
                    "invalid wildcard in {:?}/{}",
                    cat.id,
                    preset.id
                );
            }
        }
    }

    #[test]
    fn test_unknown_preset_returns_error() {
        assert!(build_preset_sandbox(AppCategory::AiAgent, "nonexistent", AppType::Tui, None).is_err());
    }

    #[test]
    fn test_all_presets_pass_live_srt_sidecar_strict_schema() {
        let triple = env!("TAURI_ENV_TARGET_TRIPLE");
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let sidecar = manifest_dir
            .join("binaries")
            .join(format!("srt-sidecar-{triple}"));

        // Only run live sidecar check when compiled binary (not 0-byte stub) is present
        let is_real_binary = fs::metadata(&sidecar).map(|m| m.len() > 1024).unwrap_or(false);
        assert!(
            is_real_binary,
            "compiled srt-sidecar expected at {} (run ./scripts/build-sidecar.sh)",
            sidecar.display()
        );

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tmp_dir = std::env::temp_dir().join(format!("sandbox-it-presets-zod-{unique}"));
        fs::create_dir_all(&tmp_dir).unwrap();

        for cat in list_categories() {
            for preset in cat.presets {
                let app_types: Vec<AppType> = if cat.id == AppCategory::AiAgent {
                    vec![AppType::Tui, AppType::Gui]
                } else {
                    vec![cat.default_app_type]
                };

                for app_type in app_types {
                    let cfg = build_preset_sandbox(
                        cat.id,
                        &preset.id,
                        app_type,
                        Some("~/Projects"),
                    )
                    .unwrap();
                    let settings_path = tmp_dir.join(format!("{}-{app_type:?}.json", preset.id));
                    let json = serde_json::to_vec(&cfg).unwrap();
                    fs::write(&settings_path, json).unwrap();

                    let output = Command::new(&sidecar)
                        .arg("--check-env")
                        .arg("--settings")
                        .arg(&settings_path)
                        .output()
                        .expect("srt-sidecar should execute");

                    assert!(
                        output.status.success(),
                        "srt-sidecar rejected {:?}/{}/{app_type:?}: stderr={}",
                        cat.id,
                        preset.id,
                        String::from_utf8_lossy(&output.stderr)
                    );
                }
            }
        }

        let _ = fs::remove_dir_all(&tmp_dir);
    }

    #[test]
    fn test_telemetry_opt_out_passes_live_srt_sidecar_strict_schema() {
        let triple = env!("TAURI_ENV_TARGET_TRIPLE");
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let sidecar = manifest_dir
            .join("binaries")
            .join(format!("srt-sidecar-{triple}"));

        let is_real_binary = fs::metadata(&sidecar).map(|m| m.len() > 1024).unwrap_or(false);
        assert!(
            is_real_binary,
            "compiled srt-sidecar expected at {} (run ./scripts/build-sidecar.sh)",
            sidecar.display()
        );

        let env_out = Command::new(&sidecar)
            .arg("--check-env")
            .output()
            .expect("srt-sidecar --check-env should execute");
        assert!(
            env_out.status.success(),
            "srt-sidecar --check-env failed: stderr={}",
            String::from_utf8_lossy(&env_out.stderr)
        );
        let env_json: serde_json::Value =
            serde_json::from_slice(&env_out.stdout).expect("check-env JSON");
        let version_str = env_json
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("0.0.0");
        let mut parts = version_str
            .split(['.', '-', '+'])
            .filter_map(|p| p.parse::<u32>().ok());
        let semver = (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        );
        assert!(
            semver >= (0, 10, 1),
            "bundled srt-sidecar must be >= 0.10.1 (got v{version_str}); run ./scripts/build-sidecar.sh"
        );

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let tmp_dir = std::env::temp_dir().join(format!("sandbox-it-telemetry-zod-{unique}"));
        fs::create_dir_all(&tmp_dir).unwrap();

        let mut cfg = build_preset_sandbox(
            AppCategory::WebBrowser,
            "safe-browsing",
            AppType::Gui,
            None,
        )
        .unwrap();
        cfg.telemetry = Some(super::super::schema::TelemetryConfig {
            filesystem: Some(false),
        });
        let settings_path = tmp_dir.join("telemetry-off.json");
        fs::write(&settings_path, serde_json::to_vec(&cfg).unwrap()).unwrap();

        let output = Command::new(&sidecar)
            .arg("--check-env")
            .arg("--settings")
            .arg(&settings_path)
            .output()
            .expect("srt-sidecar should execute");

        let _ = fs::remove_dir_all(&tmp_dir);
        assert!(
            output.status.success(),
            "srt-sidecar v{version_str} rejected telemetry.filesystem=false: stderr={}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use crate::profiles::schema::{validate_profile_id, AppProfile, AppType, LauncherState};
use crate::profiles::store::ProfileStore;
use crate::sessions::shell_quote;

pub fn sanitize_bundle_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || matches!(c, '/' | '\\' | ':' | '\0') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.is_empty() {
        "App".to_string()
    } else {
        collapsed
    }
}

fn bundle_dir_path(apps_dir: &Path, profile: &AppProfile) -> Result<PathBuf, String> {
    validate_profile_id(&profile.id)?;
    let display = sanitize_bundle_name(&profile.name);
    Ok(apps_dir.join(format!("{display} (Sandboxed).app")))
}

pub fn render_macos_launcher_script(profile: &AppProfile, sandbox_it_exe: &Path) -> String {
    let exe_q = shell_quote(&sandbox_it_exe.to_string_lossy());
    let id_q = shell_quote(&profile.id);

    match profile.app_type {
        AppType::Gui => {
            format!("#!/bin/sh\nexec {exe_q} --run {id_q} \"$@\"\n")
        }
        AppType::Tui | AppType::Cli => {
            // Avoid osascript Automation TCC prompts by opening a sibling .command
            // script via `open -a`; respects SANDBOX_IT_TERMINAL when set.
            "#!/bin/sh\nDIR=\"$(cd \"$(dirname \"$0\")\" && pwd)\"\nexec /usr/bin/open -a \"${SANDBOX_IT_TERMINAL:-Terminal}\" \"$DIR/run.command\"\n".to_string()
        }
    }
}

pub fn render_macos_terminal_command_script(profile: &AppProfile, sandbox_it_exe: &Path) -> String {
    let exe_q = shell_quote(&sandbox_it_exe.to_string_lossy());
    let id_q = shell_quote(&profile.id);
    format!("#!/bin/sh\nexec {exe_q} --run {id_q}\n")
}

pub fn install_macos_launcher_in_dir(
    store: &ProfileStore,
    id: &str,
    apps_dir: &Path,
    sandbox_it_exe: &Path,
    seccomp: Option<&Path>,
) -> Result<AppProfile, String> {
    let mut profile = store.get(id)?;
    let bundle_dir = bundle_dir_path(apps_dir, &profile)?;
    let macos_dir = bundle_dir.join("Contents/MacOS");
    let resources_dir = bundle_dir.join("Contents/Resources");

    fs::create_dir_all(&macos_dir)
        .map_err(|err| format!("Failed to create {}: {err}", macos_dir.display()))?;
    fs::create_dir_all(&resources_dir)
        .map_err(|err| format!("Failed to create {}: {err}", resources_dir.display()))?;

    let launcher_path = macos_dir.join("launcher");
    let script = render_macos_launcher_script(&profile, sandbox_it_exe);
    fs::write(&launcher_path, script)
        .map_err(|err| format!("Failed to write {}: {err}", launcher_path.display()))?;

    #[cfg(unix)]
    {
        let perms = fs::Permissions::from_mode(0o755);
        fs::set_permissions(&launcher_path, perms).map_err(|err| {
            format!(
                "Failed to set executable permissions on {}: {err}",
                launcher_path.display()
            )
        })?;
    }

    if matches!(profile.app_type, AppType::Tui | AppType::Cli) {
        let command_path = macos_dir.join("run.command");
        let cmd_script = render_macos_terminal_command_script(&profile, sandbox_it_exe);
        fs::write(&command_path, cmd_script)
            .map_err(|err| format!("Failed to write {}: {err}", command_path.display()))?;
        #[cfg(unix)]
        {
            fs::set_permissions(&command_path, fs::Permissions::from_mode(0o755)).map_err(|err| {
                format!(
                    "Failed to set executable permissions on {}: {err}",
                    command_path.display()
                )
            })?;
        }
    } else {
        let _ = fs::remove_file(macos_dir.join("run.command"));
    }

    let mut has_icon = false;
    if let Some(icon_str) = profile.icon.as_deref() {
        let icon_src = Path::new(icon_str);
        let icon_dst = resources_dir.join("AppIcon.icns");
        if icon_src.is_file() && icon_src.extension().and_then(|e| e.to_str()) == Some("icns") {
            fs::copy(icon_src, &icon_dst).map_err(|err| {
                format!(
                    "Failed to copy icon {} -> {}: {err}",
                    icon_src.display(),
                    icon_dst.display()
                )
            })?;
            has_icon = true;
        } else {
            #[cfg(target_os = "macos")]
            if icon_src.is_dir() && icon_src.extension().and_then(|e| e.to_str()) == Some("app") {
                has_icon = crate::icons::export_app_bundle_icns(icon_src, &icon_dst);
            }
        }
    }

    let display_name = format!("{} (Sandboxed)", sanitize_bundle_name(&profile.name));
    let mut dict = plist::Dictionary::new();
    dict.insert("CFBundleName".into(), plist::Value::String(display_name.clone()));
    dict.insert(
        "CFBundleDisplayName".into(),
        plist::Value::String(display_name),
    );
    dict.insert(
        "CFBundleIdentifier".into(),
        plist::Value::String(format!("com.sandbox-it.launcher.{}", profile.id)),
    );
    dict.insert(
        "CFBundleExecutable".into(),
        plist::Value::String("launcher".into()),
    );
    dict.insert(
        "CFBundlePackageType".into(),
        plist::Value::String("APPL".into()),
    );
    dict.insert(
        "CFBundleShortVersionString".into(),
        plist::Value::String("1.0".into()),
    );
    dict.insert("CFBundleVersion".into(), plist::Value::String("1.0".into()));
    dict.insert("LSUIElement".into(), plist::Value::Boolean(false));
    dict.insert(
        "X-Sandbox-It-Profile".into(),
        plist::Value::String(profile.id.clone()),
    );
    if has_icon {
        dict.insert(
            "CFBundleIconFile".into(),
            plist::Value::String("AppIcon.icns".into()),
        );
    }

    let plist_path = bundle_dir.join("Contents/Info.plist");
    plist::Value::Dictionary(dict)
        .to_file_xml(&plist_path)
        .map_err(|err| format!("Failed to write {}: {err}", plist_path.display()))?;

    #[cfg(target_os = "macos")]
    {
        // Ad-hoc sign so Gatekeeper accepts the bundle on first double-click.
        let sign = std::process::Command::new("codesign")
            .args(["--force", "--sign", "-", "-vv"])
            .arg(&bundle_dir)
            .output()
            .map_err(|err| format!("Failed to codesign wrapper bundle: {err}"))?;
        if !sign.status.success() {
            return Err(format!(
                "Failed to codesign wrapper bundle: {}",
                String::from_utf8_lossy(&sign.stderr)
            ));
        }
    }

    profile.launcher = LauncherState {
        installed: true,
        path: Some(bundle_dir.to_string_lossy().into_owned()),
    };

    store.save(&mut profile, seccomp)
}

pub fn remove_macos_launcher_in_dir(
    store: &ProfileStore,
    id: &str,
    apps_dir: &Path,
    seccomp: Option<&Path>,
) -> Result<AppProfile, String> {
    let mut profile = store.get(id)?;
    let expected_bundle = bundle_dir_path(apps_dir, &profile)?;

    let mut targets = vec![expected_bundle];
    if let Some(stored) = profile.launcher.path.as_deref() {
        let stored_path = PathBuf::from(stored);
        let safe_name = stored_path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(" (Sandboxed).app"));
        let no_traversal = !stored_path
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir));
        if safe_name
            && no_traversal
            && stored_path.parent() == Some(apps_dir)
            && !targets.contains(&stored_path)
        {
            targets.push(stored_path);
        }
    }

    for target in targets {
        match fs::remove_dir_all(&target) {
            Ok(()) => {}
            Err(err) if err.kind() == ErrorKind::NotFound => {}
            Err(err) => {
                return Err(format!("Failed to remove {}: {err}", target.display()));
            }
        }
    }

    profile.launcher = LauncherState {
        installed: false,
        path: None,
    };

    store.save(&mut profile, seccomp)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::macos_discovery::parse_macos_app_bundle;
    use crate::profiles::schema::{AppCategory, AppType};
    use crate::profiles::store::CreateProfileInput;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempMacLauncherEnv {
        root: PathBuf,
    }

    impl TempMacLauncherEnv {
        fn new(tag: &str) -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir().join(format!("sandbox-it-maclaunch-{tag}-{unique}"));
            fs::create_dir_all(&root).unwrap();
            Self { root }
        }

        fn store(&self) -> ProfileStore {
            ProfileStore::new(self.root.join("profiles"), self.root.join("runtime"))
        }

        fn apps_dir(&self) -> PathBuf {
            self.root.join("Applications")
        }
    }

    impl Drop for TempMacLauncherEnv {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn mk_profile(
        store: &ProfileStore,
        name: &str,
        app_type: AppType,
        icon: Option<String>,
    ) -> AppProfile {
        store
            .create_from_preset(
                CreateProfileInput {
                    id: None,
                    name: name.to_string(),
                    app_type,
                    category: match app_type {
                        AppType::Gui => AppCategory::AudioProduction,
                        AppType::Tui | AppType::Cli => AppCategory::AiAgent,
                    },
                    preset_id: match app_type {
                        AppType::Gui => "offline-studio".to_string(),
                        AppType::Tui | AppType::Cli => "project-only".to_string(),
                    },
                    icon,
                    app_id: None,
                    command: format!("/Applications/{}.app/Contents/MacOS/{}", name, name),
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
                },
                None,
            )
            .unwrap()
    }

    #[test]
    fn test_render_macos_launcher_script_gui_and_tui() {
        let env = TempMacLauncherEnv::new("script");
        let store = env.store();

        let gui = mk_profile(&store, "Audacity", AppType::Gui, None);
        let gui_script = render_macos_launcher_script(
            &gui,
            Path::new("/Applications/Sandbox-It.app/Contents/MacOS/sandbox-it"),
        );
        assert!(gui_script.starts_with("#!/bin/sh\n"));
        assert!(gui_script.contains("'/Applications/Sandbox-It.app/Contents/MacOS/sandbox-it' --run 'audacity'"));

        let tui = mk_profile(&store, "OpenCode", AppType::Tui, None);
        let tui_script = render_macos_launcher_script(&tui, Path::new("/usr/local/bin/sandbox-it"));
        assert!(tui_script.contains("/usr/bin/open -a"));
        assert!(tui_script.contains("run.command"));
        assert!(!tui_script.contains("osascript"));
        let cmd_script =
            render_macos_terminal_command_script(&tui, Path::new("/usr/local/bin/sandbox-it"));
        assert!(cmd_script.contains("'/usr/local/bin/sandbox-it' --run 'opencode'"));
    }

    #[test]
    fn test_install_and_remove_macos_wrapper_app_bundle_and_icns_copy() {
        let env = TempMacLauncherEnv::new("bundle");
        let store = env.store();
        let apps_dir = env.apps_dir();
        let fake_icns = env.root.join("Original.icns");
        fs::write(&fake_icns, b"icns-bytes").unwrap();

        mk_profile(
            &store,
            "Audacity/Pro",
            AppType::Gui,
            Some(fake_icns.to_string_lossy().into_owned()),
        );

        let installed = install_macos_launcher_in_dir(
            &store,
            "audacity-pro",
            &apps_dir,
            Path::new("/Applications/Sandbox-It.app/Contents/MacOS/sandbox-it"),
            None,
        )
        .expect("install macos wrapper should succeed");

        let bundle_dir = apps_dir.join("Audacity Pro (Sandboxed).app");
        let launcher_bin = bundle_dir.join("Contents/MacOS/launcher");
        let copied_icns = bundle_dir.join("Contents/Resources/AppIcon.icns");
        let info_plist = bundle_dir.join("Contents/Info.plist");

        assert!(bundle_dir.is_dir());
        assert!(launcher_bin.is_file());
        assert_ne!(fs::metadata(&launcher_bin).unwrap().permissions().mode() & 0o111, 0);
        assert_eq!(fs::read(&copied_icns).unwrap(), b"icns-bytes");
        assert!(info_plist.is_file());
        #[cfg(target_os = "macos")]
        {
            let verify = std::process::Command::new("codesign")
                .args(["--verify", "--deep", "-vv"])
                .arg(&bundle_dir)
                .output()
                .unwrap();
            assert!(
                verify.status.success(),
                "wrapper bundle must be signed: {}",
                String::from_utf8_lossy(&verify.stderr)
            );
            // Launch sanity: the signed launcher script must still parse as sh.
            let syntax = std::process::Command::new("sh")
                .arg("-n")
                .arg(&launcher_bin)
                .output()
                .unwrap();
            assert!(
                syntax.status.success(),
                "launcher script must parse after signing: {}",
                String::from_utf8_lossy(&syntax.stderr)
            );
        }
        assert!(installed.launcher.installed);
        assert_eq!(
            installed.launcher.path.as_deref(),
            Some(bundle_dir.to_string_lossy().as_ref())
        );

        let removed = remove_macos_launcher_in_dir(&store, "audacity-pro", &apps_dir, None)
            .expect("remove macos wrapper should succeed");
        assert!(!bundle_dir.exists());
        assert!(!removed.launcher.installed);
        assert_eq!(removed.launcher.path, None);
    }

    #[test]
    fn test_remove_macos_launcher_ignores_stored_path_outside_apps_dir() {
        let env = TempMacLauncherEnv::new("outside-path");
        let store = env.store();
        let apps_dir = env.apps_dir();
        fs::create_dir_all(&apps_dir).unwrap();

        let outside = env.root.join("Victim (Sandboxed).app");
        fs::create_dir_all(&outside).unwrap();

        let mut profile = mk_profile(&store, "Audacity", AppType::Gui, None);
        profile.launcher = LauncherState {
            installed: true,
            path: Some(outside.to_string_lossy().into_owned()),
        };
        store.save(&mut profile, None).unwrap();

        remove_macos_launcher_in_dir(&store, "audacity", &apps_dir, None)
            .expect("remove should succeed");
        assert!(outside.is_dir(), "path outside apps_dir must never be removed");
    }

    #[test]
    fn test_macos_wrapper_info_plist_parses_and_is_skipped_by_discovery() {
        let env = TempMacLauncherEnv::new("plist");
        let store = env.store();
        let apps_dir = env.apps_dir();
        mk_profile(&store, "Audacity", AppType::Gui, None);

        install_macos_launcher_in_dir(
            &store,
            "audacity",
            &apps_dir,
            Path::new("/usr/local/bin/sandbox-it"),
            None,
        )
        .unwrap();

        let bundle_dir = apps_dir.join("Audacity (Sandboxed).app");
        let plist_val = plist::Value::from_file(bundle_dir.join("Contents/Info.plist")).unwrap();
        let dict = plist_val.as_dictionary().unwrap();
        assert_eq!(
            dict.get("CFBundleIdentifier").and_then(|v| v.as_string()),
            Some("com.sandbox-it.launcher.audacity")
        );
        assert_eq!(
            dict.get("CFBundleExecutable").and_then(|v| v.as_string()),
            Some("launcher")
        );
        assert_eq!(
            dict.get("X-Sandbox-It-Profile").and_then(|v| v.as_string()),
            Some("audacity")
        );

        // Wrapper bundles must never re-appear in macOS app discovery
        assert!(parse_macos_app_bundle(&bundle_dir).is_none());
    }
}

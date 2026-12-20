use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::discovery::DiscoveredApp;

fn map_apple_category(raw: &str) -> Vec<String> {
    let lower = raw.to_ascii_lowercase();
    let mut out = Vec::new();
    if lower.contains("music") || lower.contains("audio") {
        out.push("Audio".to_string());
    }
    if lower.contains("video") {
        out.push("Video".to_string());
    }
    if lower.contains("graphics") || lower.contains("photography") {
        out.push("Graphics".to_string());
    }
    if lower.contains("developer") {
        out.push("Development".to_string());
    }
    if lower.contains("productivity") || lower.contains("business") || lower.contains("social") {
        out.push("Office".to_string());
    }
    if lower.contains("utilities") {
        out.push("Utility".to_string());
    }
    // Catch-all: games, news, sports, etc. still get the generic bucket so the
    // wizard can preselect something; the user can override the suggestion.
    if out.is_empty() {
        out.push("Utility".to_string());
    }
    out
}

pub fn parse_macos_app_bundle(bundle_dir: &Path) -> Option<DiscoveredApp> {
    if !bundle_dir.is_dir() {
        return None;
    }
    if bundle_dir.extension().and_then(|e| e.to_str()) != Some("app") {
        return None;
    }
    let file_name = bundle_dir.file_name()?.to_str()?;
    if file_name.ends_with(" (Sandboxed).app") {
        return None;
    }

    let info_path = bundle_dir.join("Contents/Info.plist");
    let plist_val = plist::Value::from_file(&info_path).ok()?;
    let dict = plist_val.as_dictionary()?;

    if dict.contains_key("X-Sandbox-It-Profile") {
        return None;
    }

    let bundle_id = dict
        .get("CFBundleIdentifier")
        .and_then(|v| v.as_string())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    if let Some(ref bid) = bundle_id {
        if bid.starts_with("com.sandbox-it.launcher.") {
            return None;
        }
    }

    let executable = dict
        .get("CFBundleExecutable")
        .and_then(|v| v.as_string())
        .map(str::trim)
        .filter(|s| !s.is_empty())?;

    let stem = bundle_dir.file_stem()?.to_str()?.to_string();
    let name = dict
        .get("CFBundleDisplayName")
        .and_then(|v| v.as_string())
        .or_else(|| dict.get("CFBundleName").and_then(|v| v.as_string()))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| stem.clone());

    let command = bundle_dir
        .join("Contents/MacOS")
        .join(executable)
        .to_string_lossy()
        .into_owned();

    let icon = dict
        .get("CFBundleIconFile")
        .and_then(|v| v.as_string())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|raw_icon| {
            let icns_name = if raw_icon.ends_with(".icns") {
                raw_icon.to_string()
            } else {
                format!("{raw_icon}.icns")
            };
            let candidate = bundle_dir.join("Contents/Resources").join(&icns_name);
            if candidate.is_file() {
                candidate.to_string_lossy().into_owned()
            } else {
                raw_icon.to_string()
            }
        })
        // Modern Apple apps ship Assets.car icons without CFBundleIconFile;
        // store the .app bundle path so icons.rs can render via NSWorkspace.
        .or_else(|| Some(bundle_dir.to_string_lossy().into_owned()));

    let categories = dict
        .get("LSApplicationCategoryType")
        .and_then(|v| v.as_string())
        .map(map_apple_category)
        .unwrap_or_default();

    Some(DiscoveredApp {
        id: bundle_id.unwrap_or(stem),
        name,
        command,
        args: vec![],
        icon,
        terminal: false,
        desktop_file: bundle_dir.display().to_string(),
        categories,
        keywords: vec![],
        mime_types: vec![],
        comment: None,
    })
}

pub fn scan_macos_app_dirs(dirs: &[PathBuf]) -> Vec<DiscoveredApp> {
    let mut seen_ids = HashSet::new();
    let mut apps = Vec::new();

    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        let mut bundles: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir() && p.extension().and_then(|e| e.to_str()) == Some("app"))
            .collect();
        bundles.sort();

        for bundle in bundles {
            if let Some(app) = parse_macos_app_bundle(&bundle) {
                if seen_ids.insert(app.id.clone()) {
                    apps.push(app);
                }
            }
        }
    }

    apps.sort_by(|a, b| {
        a.name
            .to_lowercase()
            .cmp(&b.name.to_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    apps
}

pub fn default_macos_app_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join("Applications"));
    }
    dirs.push(PathBuf::from("/Applications"));
    dirs.push(PathBuf::from("/System/Applications"));
    dirs
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    struct TempMacDir {
        root: PathBuf,
    }

    impl TempMacDir {
        fn new(tag: &str) -> Self {
            let unique = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let root = std::env::temp_dir().join(format!("sandbox-it-macdisc-{tag}-{unique}"));
            fs::create_dir_all(&root).unwrap();
            Self { root }
        }
    }

    impl Drop for TempMacDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.root);
        }
    }

    fn create_bundle(
        parent: &Path,
        bundle_name: &str,
        dict: plist::Dictionary,
        binary_plist: bool,
        with_icns: Option<&str>,
    ) -> PathBuf {
        let bundle = parent.join(bundle_name);
        let macos_dir = bundle.join("Contents/MacOS");
        let res_dir = bundle.join("Contents/Resources");
        fs::create_dir_all(&macos_dir).unwrap();
        fs::create_dir_all(&res_dir).unwrap();

        if let Some(icns_name) = with_icns {
            fs::write(res_dir.join(icns_name), b"icns-stub").unwrap();
        }

        let plist_path = bundle.join("Contents/Info.plist");
        let val = plist::Value::Dictionary(dict);
        if binary_plist {
            val.to_file_binary(&plist_path).unwrap();
        } else {
            val.to_file_xml(&plist_path).unwrap();
        }
        bundle
    }

    fn app_dict(
        id: &str,
        name: &str,
        exec: &str,
        icon: Option<&str>,
        cat: Option<&str>,
    ) -> plist::Dictionary {
        let mut d = plist::Dictionary::new();
        d.insert("CFBundleIdentifier".into(), plist::Value::String(id.into()));
        d.insert("CFBundleName".into(), plist::Value::String(name.into()));
        d.insert("CFBundleExecutable".into(), plist::Value::String(exec.into()));
        if let Some(ic) = icon {
            d.insert("CFBundleIconFile".into(), plist::Value::String(ic.into()));
        }
        if let Some(c) = cat {
            d.insert(
                "LSApplicationCategoryType".into(),
                plist::Value::String(c.into()),
            );
        }
        d
    }

    #[test]
    fn test_map_apple_category_covers_mapped_and_unmapped_values() {
        assert_eq!(map_apple_category("public.app-category.music"), vec!["Audio".to_string()]);
        assert_eq!(map_apple_category("public.app-category.utilities"), vec!["Utility".to_string()]);
        // Unmapped Apple values still get the generic bucket, never an empty list.
        assert_eq!(map_apple_category("public.app-category.games"), vec!["Utility".to_string()]);
        assert_eq!(map_apple_category("public.app-category.news"), vec!["Utility".to_string()]);
    }

    #[test]
    fn test_parse_macos_app_bundle_xml_and_binary_plist() {
        let tmp = TempMacDir::new("xml-bin");

        let xml_bundle = create_bundle(
            &tmp.root,
            "Audacity.app",
            app_dict(
                "org.audacityteam.audacity",
                "Audacity",
                "Audacity",
                Some("Audacity"),
                Some("public.app-category.music"),
            ),
            false,
            Some("Audacity.icns"),
        );
        let xml_app = parse_macos_app_bundle(&xml_bundle).expect("xml plist should parse");
        assert_eq!(xml_app.id, "org.audacityteam.audacity");
        assert_eq!(xml_app.name, "Audacity");
        assert_eq!(
            xml_app.command,
            xml_bundle.join("Contents/MacOS/Audacity").to_string_lossy()
        );
        assert_eq!(
            xml_app.icon.as_deref(),
            Some(
                xml_bundle
                    .join("Contents/Resources/Audacity.icns")
                    .to_string_lossy()
                    .as_ref()
            )
        );
        assert!(!xml_app.terminal);
        assert!(xml_app.categories.contains(&"Audio".to_string()));

        let bin_bundle = create_bundle(
            &tmp.root,
            "Firefox.app",
            app_dict(
                "org.mozilla.firefox",
                "Firefox",
                "firefox",
                None,
                Some("public.app-category.utilities"),
            ),
            true,
            None,
        );
        let bin_app = parse_macos_app_bundle(&bin_bundle).expect("binary plist should parse");
        assert_eq!(bin_app.id, "org.mozilla.firefox");
        assert_eq!(bin_app.name, "Firefox");
    }

    #[test]
    fn test_parse_macos_app_bundle_skips_sandbox_it_wrappers() {
        let tmp = TempMacDir::new("skip");

        let by_id = create_bundle(
            &tmp.root,
            "Wrapped.app",
            app_dict("com.sandbox-it.launcher.audacity", "Audacity", "launcher", None, None),
            false,
            None,
        );
        assert!(parse_macos_app_bundle(&by_id).is_none());

        let mut custom_key = app_dict("org.custom.app", "Custom", "run", None, None);
        custom_key.insert(
            "X-Sandbox-It-Profile".into(),
            plist::Value::String("custom".into()),
        );
        let by_key = create_bundle(&tmp.root, "Custom.app", custom_key, false, None);
        assert!(parse_macos_app_bundle(&by_key).is_none());

        let by_name = create_bundle(
            &tmp.root,
            "App (Sandboxed).app",
            app_dict("org.other.app", "App (Sandboxed)", "run", None, None),
            false,
            None,
        );
        assert!(parse_macos_app_bundle(&by_name).is_none());
    }

    #[test]
    fn test_scan_macos_app_dirs_deduplicates_user_over_system() {
        let tmp = TempMacDir::new("scan");
        let user_dir = tmp.root.join("user");
        let sys_dir = tmp.root.join("sys");
        fs::create_dir_all(&user_dir).unwrap();
        fs::create_dir_all(&sys_dir).unwrap();

        create_bundle(
            &user_dir,
            "Audacity.app",
            app_dict("org.audacityteam.audacity", "Audacity User", "Audacity", None, None),
            false,
            None,
        );
        create_bundle(
            &sys_dir,
            "Audacity.app",
            app_dict("org.audacityteam.audacity", "Audacity System", "Audacity", None, None),
            false,
            None,
        );
        create_bundle(
            &sys_dir,
            "Safari.app",
            app_dict("com.apple.Safari", "Safari", "Safari", None, None),
            false,
            None,
        );

        let apps = scan_macos_app_dirs(&[user_dir, sys_dir]);
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].name, "Audacity User");
        assert_eq!(apps[1].name, "Safari");
    }
}

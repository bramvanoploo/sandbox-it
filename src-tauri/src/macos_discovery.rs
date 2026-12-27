use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use crate::discovery::DiscoveredApp;

const SYSTEM_APP_REASON: &str =
    "macOS only launches Apple system apps through Launch Services — sandbox-it cannot run them under a sandbox profile.";
const EMBEDDED_CONSTRAINT_NOTE: &str =
    "This app embeds macOS launch constraints — macOS may refuse to run it under a sandbox profile.";

fn embedded_constraint_present(codesign_output: &str) -> bool {
    // Library-load constraints don't block exec (verified: app with library
    // constraint runs fine), so only self/parent/responsible count.
    [
        "Has Self Launch Constraints",
        "Has Parent Launch Constraints",
        "Has Responsible Launch Constraints",
    ]
    .iter()
    .any(|marker| codesign_output.contains(marker))
}

/// What sandbox-it can say about a bundle's macOS launch constraints.
#[derive(Clone, PartialEq, Debug)]
enum LaunchVerdict {
    /// AMFI kills it at exec — Apple system apps carry trust-cache constraints.
    Blocked(&'static str),
    /// Embedded constraints; may or may not block (Safari launches fine).
    MayBlock(&'static str),
    Fine,
}

type BundleFingerprint = (
    Option<std::time::SystemTime>,
    Option<std::time::SystemTime>,
    Option<std::time::SystemTime>,
);

fn bundle_fingerprint(bundle_dir: &Path) -> Option<BundleFingerprint> {
    let mtime = |p: &Path| fs::metadata(p).and_then(|m| m.modified()).ok();
    let fp = (
        mtime(bundle_dir),
        mtime(&bundle_dir.join("Contents/Info.plist")),
        mtime(&bundle_dir.join("Contents/_CodeSignature/CodeResources")),
    );
    if fp.0.is_none() && fp.1.is_none() && fp.2.is_none() {
        None
    } else {
        Some(fp)
    }
}

// Cached verdicts are keyed by bundle, Info.plist, and CodeResources
// modification times, so an app updated in place is re-checked instead of
// keeping its first verdict.
static LAUNCH_INFO_CACHE: Mutex<Option<HashMap<PathBuf, (BundleFingerprint, LaunchVerdict)>>> =
    Mutex::new(None);

fn launch_info_cache() -> std::sync::MutexGuard<
    'static,
    Option<HashMap<PathBuf, (BundleFingerprint, LaunchVerdict)>>,
> {
    LAUNCH_INFO_CACHE.lock().unwrap_or_else(|e| e.into_inner())
}

fn launch_constraint_verdict(bundle_dir: &Path) -> LaunchVerdict {
    // Lexical by design: canonicalize would fold /Applications/Safari.app into
    // /System/... and wrongly block it. A symlink to a system app elsewhere slips through.
    if bundle_dir.starts_with("/System/") {
        return LaunchVerdict::Blocked(SYSTEM_APP_REASON);
    }
    let fingerprint = bundle_fingerprint(bundle_dir);
    let cached = launch_info_cache();
    if let Some((_, verdict)) = cached
        .as_ref()
        .and_then(|map| map.get(bundle_dir))
        .filter(|(cached_fp, _)| Some(*cached_fp) == fingerprint)
    {
        return verdict.clone();
    }
    drop(cached);
    // codesign writes its display output to stderr; both streams are checked.
    let verdict = match Command::new("codesign").args(["-d", "-vvvv"]).arg(bundle_dir).output() {
        Ok(out) => {
            let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
            text.push_str(&String::from_utf8_lossy(&out.stderr));
            if embedded_constraint_present(&text) {
                LaunchVerdict::MayBlock(EMBEDDED_CONSTRAINT_NOTE)
            } else {
                LaunchVerdict::Fine
            }
        }
        // codesign missing or broken: treat as fine, but cache it so we don't retry per app.
        Err(_) => LaunchVerdict::Fine,
    };
    if let Some(fp) = fingerprint {
        launch_info_cache()
            .get_or_insert_with(HashMap::new)
            .insert(bundle_dir.to_path_buf(), (fp, verdict.clone()));
    }
    verdict
}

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

    let verdict = launch_constraint_verdict(bundle_dir);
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
        macos_launch_blocked: matches!(verdict, LaunchVerdict::Blocked(_)),
        macos_launch_note: match verdict {
            LaunchVerdict::Blocked(reason) | LaunchVerdict::MayBlock(reason) => Some(reason.to_string()),
            LaunchVerdict::Fine => None,
        },
    })
}

pub fn scan_macos_app_dirs(
    dirs: &[PathBuf],
    mut on_progress: impl FnMut(usize, usize) + Send,
) -> Vec<DiscoveredApp> {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let mut bundles: Vec<PathBuf> = Vec::new();
    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        let mut dir_bundles: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir() && p.extension().and_then(|e| e.to_str()) == Some("app"))
            .collect();
        dir_bundles.sort();
        bundles.extend(dir_bundles);
    }

    let total = bundles.len();
    if total == 0 {
        return Vec::new();
    }

    let next_idx = AtomicUsize::new(0);
    let results: Mutex<Vec<(usize, DiscoveredApp)>> = Mutex::new(Vec::new());
    let progress_cb: Mutex<(usize, &mut (dyn FnMut(usize, usize) + Send))> =
        Mutex::new((0, &mut on_progress));
    let worker_count = total.min(4);

    std::thread::scope(|scope| {
        for _ in 0..worker_count {
            let bundles = &bundles;
            let next_idx = &next_idx;
            let results = &results;
            let progress_cb = &progress_cb;
            scope.spawn(move || loop {
                let idx = next_idx.fetch_add(1, Ordering::Relaxed);
                if idx >= total {
                    break;
                }
                if let Some(app) = parse_macos_app_bundle(&bundles[idx]) {
                    results.lock().unwrap_or_else(|e| e.into_inner()).push((idx, app));
                }
                if let Ok(mut guard) = progress_cb.lock() {
                    guard.0 += 1;
                    let done = guard.0;
                    (guard.1)(done, total);
                }
            });
        }
    });

    let mut indexed = results.into_inner().unwrap_or_else(|e| e.into_inner());
    indexed.sort_by_key(|(idx, _)| *idx);

    let mut seen_ids = HashSet::new();
    let mut apps = Vec::new();
    for (_, app) in indexed {
        if seen_ids.insert(app.id.clone()) {
            apps.push(app);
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
    fn test_launch_constraint_verdict_detection() {
        // /System/ apps are a certain block (trust cache), no subprocess needed.
        assert_eq!(
            launch_constraint_verdict(Path::new("/System/Applications/TextEdit.app")),
            LaunchVerdict::Blocked(SYSTEM_APP_REASON)
        );
        // Embedded self/parent/responsible constraints → advisory note, not a block.
        for marker in [
            "Has Self Launch Constraints",
            "Has Parent Launch Constraints",
            "Has Responsible Launch Constraints",
        ] {
            assert!(
                embedded_constraint_present(&format!("Launch Constraints:\n\t{marker}\n")),
                "{marker} must count"
            );
        }
        assert!(!embedded_constraint_present("Launch Constraints:\n\tHas Library Load Constraints\n"));
        assert!(!embedded_constraint_present("CodeDirectory v=20400 flags=0x2(adhoc)\nSignature=adhoc\n"));
        // Cache populated: the verdict is stored and reused on repeat lookups.
        let tmp = TempMacDir::new("cache");
        let bundle = create_bundle(
            &tmp.root,
            "Cache.app",
            app_dict("org.cache.app", "Cache", "run", None, None),
            false,
            None,
        );
        let first = launch_constraint_verdict(&bundle);
        assert!(launch_info_cache().as_ref().unwrap().contains_key(&bundle));
        assert_eq!(launch_constraint_verdict(&bundle), first);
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

    // Runs on the macos-15-intel CI leg; TextEdit ships with every macOS.
    #[cfg(target_os = "macos")]
    #[test]
    fn test_system_app_bundle_assembles_blocked_fields() {
        let app = parse_macos_app_bundle(Path::new("/System/Applications/TextEdit.app"))
            .expect("TextEdit.app ships with macOS");
        assert!(app.macos_launch_blocked);
        assert_eq!(app.macos_launch_note, Some(SYSTEM_APP_REASON.to_string()));
    }

    #[test]
    fn test_scan_reports_progress_per_bundle() {
        let tmp = TempMacDir::new("progress");
        create_bundle(
            &tmp.root,
            "One.app",
            app_dict("org.one", "One", "run", None, None),
            false,
            None,
        );
        create_bundle(
            &tmp.root,
            "Two.app",
            app_dict("org.two", "Two", "run", None, None),
            false,
            None,
        );

        let mut events = vec![];
        let apps = scan_macos_app_dirs(&[tmp.root.clone()], |done, total| events.push((done, total)));
        assert_eq!(apps.len(), 2);
        assert_eq!(events, vec![(1, 2), (2, 2)]);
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

        let apps = scan_macos_app_dirs(&[user_dir, sys_dir], &|_, _| {});
        assert_eq!(apps.len(), 2);
        assert_eq!(apps[0].name, "Audacity User");
        assert_eq!(apps[1].name, "Safari");
    }
}

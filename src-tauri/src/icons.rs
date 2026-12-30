use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

const MAX_ICON_BYTES: u64 = 2 * 1024 * 1024;
const UI_ICON_MAX_PX: u32 = 64;
const CACHE_TTL: Duration = Duration::from_secs(30 * 86400);
// Misses expire fast: an app installed after a failed lookup must not stay
// icon-less for the full 30-day hit TTL.
const MISS_TTL: Duration = Duration::from_secs(86400);

fn downscale_png_if_needed(bytes: &[u8], max_px: u32) -> Vec<u8> {
    let Ok(img) = image::load_from_memory(bytes) else {
        return bytes.to_vec();
    };
    if img.width() <= max_px && img.height() <= max_px {
        return bytes.to_vec();
    }
    let resized = img.thumbnail(max_px, max_px);
    let mut out = std::io::Cursor::new(Vec::new());
    if resized.write_to(&mut out, image::ImageFormat::Png).is_ok() {
        out.into_inner()
    } else {
        bytes.to_vec()
    }
}
const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

const fn make_b64_lut() -> [u8; 256] {
    let mut lut = [0xffu8; 256];
    let mut i = 0;
    while i < 64 {
        lut[B64[i] as usize] = i as u8;
        i += 1;
    }
    lut
}

const B64_LUT: [u8; 256] = make_b64_lut();

pub fn base64_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity((bytes.len() + 2) / 3 * 4);
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            chunk.get(1).copied().unwrap_or(0),
            chunk.get(2).copied().unwrap_or(0),
        ];
        out.push(B64[(b[0] >> 2) as usize] as char);
        out.push(B64[(((b[0] & 0x03) << 4) | (b[1] >> 4)) as usize] as char);
        if chunk.len() > 1 {
            out.push(B64[(((b[1] & 0x0f) << 2) | (b[2] >> 6)) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(B64[(b[2] & 0x3f) as usize] as char);
        }
        if chunk.len() == 1 {
            out.push_str("==");
        } else if chunk.len() == 2 {
            out.push('=');
        }
    }
    out
}

/// Strict inverse of [base64_encode]: '=' only allowed trailing in the final
/// chunk. Used for the tray's PNG data URLs, which we produce ourselves.
pub(crate) fn base64_decode(input: &str) -> Option<Vec<u8>> {
    if !input.is_empty() && input.len() % 4 != 0 {
        return None;
    }
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(input.len() / 4 * 3);
    for (i, chunk) in bytes.chunks(4).enumerate() {
        let last = i == bytes.len() / 4 - 1;
        if chunk[0] == b'=' {
            return None; // all-pad chunk is not canonical
        }
        let mut vals = [0u64; 4];
        for (j, &c) in chunk.iter().enumerate() {
            if c == b'=' {
                if !last || chunk[j..].iter().any(|&x| x != b'=') {
                    return None;
                }
            } else {
                let v = B64_LUT[c as usize];
                if v == 0xff {
                    return None;
                }
                vals[j] = v as u64;
            }
        }
        // Trailing '=' count: two pads → 1 byte, one pad → 2, none → 3.
        // Three pads are never canonical.
        if last && chunk[1] == b'=' && chunk[2] == b'=' {
            return None;
        }
        let n = if !last || (chunk[2] != b'=' && chunk[3] != b'=') {
            3
        } else if chunk[2] == b'=' {
            1
        } else {
            2
        };
        out.push(((vals[0] << 2) | (vals[1] >> 4)) as u8);
        if n >= 2 {
            out.push(((vals[1] << 4) | (vals[2] >> 2)) as u8);
        }
        if n == 3 {
            out.push(((vals[2] << 6) | vals[3]) as u8);
        }
    }
    Some(out)
}

fn is_valid_icon_name(name: &str) -> bool {
    !name.is_empty()
        && !name.contains("..")
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '+' | '.'))
}

fn walk(dir: &Path, depth: u32, name: &str, out: &mut Vec<PathBuf>) {
    if depth > 3 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // file_type() comes from the dirent (d_type) — no per-entry stat syscall.
        if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            if !file_name.starts_with('.') {
                walk(&path, depth + 1, name, out);
            }
        } else {
            let stem = file_name
                .strip_suffix(".svg")
                .or_else(|| file_name.strip_suffix(".png"));
            // String match only: icon trees are huge and nearly everything misses.
            if stem == Some(name) {
                out.push(path);
            }
        }
    }
}

fn ext_rank(path: &Path) -> u8 {
    match path.extension().and_then(|e| e.to_str()) {
        Some("svg") => 0,
        _ => 1,
    }
}

fn candidates_for(name: &str, dirs: &[PathBuf]) -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    for dir in dirs {
        walk(dir, 0, name, &mut candidates);
    }
    candidates.sort_by_key(|p| ext_rank(p.as_path()));
    candidates
}

pub fn icon_data_url(name: &str, dirs: &[PathBuf]) -> Option<String> {
    if !is_valid_icon_name(name) {
        return None;
    }
    for path in candidates_for(name, dirs) {
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        if meta.len() > MAX_ICON_BYTES {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let mime = match path.extension().and_then(|e| e.to_str())? {
            "svg" => "image/svg+xml",
            "png" => "image/png",
            _ => continue,
        };
        let encoded = if mime == "image/png" {
            base64_encode(&downscale_png_if_needed(&bytes, UI_ICON_MAX_PX))
        } else {
            base64_encode(&bytes)
        };
        return Some(format!("data:{mime};base64,{encoded}"));
    }
    None
}

static ICON_CACHE: OnceLock<Mutex<HashMap<String, Option<String>>>> = OnceLock::new();

#[cfg(target_os = "linux")]
fn icon_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let data_home = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(dirs::data_local_dir)
        .unwrap_or_default();
    dirs.push(data_home.join("icons"));
    if let Some(raw) = std::env::var_os("XDG_DATA_DIRS") {
        dirs.extend(std::env::split_paths(&raw).map(|d| d.join("icons")));
    }
    dirs.push(PathBuf::from("/usr/share/icons"));
    dirs.push(PathBuf::from("/usr/share/pixmaps"));
    dirs
}

// icns helpers stay cross-platform so their tests run on every host; only
// resolve_app_icon picks the platform dir list.
#[allow(dead_code)]
const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";

/// `.icns` tiles embed whole PNGs; the webview cannot decode JPEG2000 tiles,
/// so take the largest embedded PNG and fall back to the category icon otherwise.
#[allow(dead_code)]
fn extract_largest_png(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut best: Option<Vec<u8>> = None;
    for i in 0..bytes.len().saturating_sub(8) {
        if &bytes[i..i + 8] != PNG_MAGIC {
            continue;
        }
        let Some(idx) = bytes[i + 8..].windows(4).position(|w| w == b"IEND") else {
            continue;
        };
        // Include the mandatory 4-byte CRC following the IEND chunk type.
        let end = (i + 8 + idx + 8).min(bytes.len());
        let tile = &bytes[i..end];
        if tile.len() > MAX_ICON_BYTES as usize {
            continue;
        }
        if best.as_ref().is_none_or(|b| tile.len() > b.len()) {
            best = Some(tile.to_vec());
        }
    }
    best
}

#[allow(dead_code)]
fn icns_file_in(dir: &Path, name: &str) -> Option<PathBuf> {
    let exact = dir.join(format!("{name}.icns"));
    if exact.is_file() {
        return Some(exact);
    }
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().and_then(|e| e.to_str()) == Some("icns"))
}

#[cfg(target_os = "macos")]
fn run_to_temp_png(prefix: &str, build_cmd: impl FnOnce(&Path) -> std::process::Command) -> Option<Vec<u8>> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_png = std::env::temp_dir().join(format!("{prefix}-{}-{seq}.png", std::process::id()));
    let status = build_cmd(&tmp_png)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .ok()?;
    let bytes = if status.success() {
        std::fs::read(&tmp_png).ok()
    } else {
        None
    };
    let _ = std::fs::remove_file(&tmp_png);
    bytes.filter(|b| !b.is_empty() && b.len() <= MAX_ICON_BYTES as usize)
}

#[cfg(target_os = "macos")]
fn sips_icns_to_png(path: &Path) -> Option<Vec<u8>> {
    run_to_temp_png("sandbox-it-icon", |tmp_png| {
        let mut cmd = std::process::Command::new("/usr/bin/sips");
        cmd.args(["-s", "format", "png", "-z", "64", "64"])
            .arg(path)
            .arg("--out")
            .arg(tmp_png);
        cmd
    })
}

#[cfg(target_os = "macos")]
fn render_app_bundle_png_to(app_path: &Path, out_png: &Path, max_px: u32) -> bool {
    if !app_path.is_dir() || app_path.extension().and_then(|e| e.to_str()) != Some("app") {
        return false;
    }
    let jxa = r#"
ObjC.import('AppKit');
function run(argv) {
  var appPath = argv[0];
  var outPath = argv[1];
  var icon = $.NSWorkspace.sharedWorkspace.iconForFile(appPath);
  icon.size = $.NSMakeSize(128, 128);
  var tiff = icon.TIFFRepresentation;
  if (!tiff) return false;
  var rep = $.NSBitmapImageRep.imageRepWithData(tiff);
  if (!rep) return false;
  var png = rep.representationUsingTypeProperties($.NSBitmapImageFileTypePNG, $());
  if (!png) return false;
  return png.writeToFileAtomically(outPath, true);
}
"#;
    let rendered = std::process::Command::new("/usr/bin/osascript")
        .args(["-l", "JavaScript", "-e", jxa])
        .arg(app_path)
        .arg(out_png)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if !rendered {
        return false;
    }
    let size = max_px.to_string();
    std::process::Command::new("/usr/bin/sips")
        .args(["-Z", &size])
        .arg(out_png)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
        && out_png.is_file()
}

#[cfg(target_os = "macos")]
fn render_app_bundle_png(app_path: &Path) -> Option<Vec<u8>> {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_png = std::env::temp_dir().join(format!(
        "sandbox-it-appicon-{}-{seq}.png",
        std::process::id()
    ));
    let bytes = if render_app_bundle_png_to(app_path, &tmp_png, 64) {
        std::fs::read(&tmp_png).ok()
    } else {
        None
    };
    let _ = std::fs::remove_file(&tmp_png);
    bytes.filter(|b| !b.is_empty() && b.len() <= MAX_ICON_BYTES as usize)
}

/// Export a macOS `.app` bundle's icon (including `Assets.car`-only system apps)
/// as an `.icns` file for wrapper launcher bundles.
#[cfg(target_os = "macos")]
pub(crate) fn export_app_bundle_icns(app_path: &Path, dst_icns: &Path) -> bool {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    let tmp_dir = std::env::temp_dir().join(format!(
        "sandbox-it-icns-src-{}-{seq}",
        std::process::id()
    ));
    let iconset_dir = tmp_dir.join("AppIcon.iconset");
    let src_png = tmp_dir.join("source.png");
    let ok = (|| {
        std::fs::create_dir_all(&iconset_dir).ok()?;
        if !render_app_bundle_png_to(app_path, &src_png, 256) {
            return None;
        }
        for (size, filename) in [
            ("128", "icon_128x128.png"),
            ("256", "icon_128x128@2x.png"),
        ] {
            let status = std::process::Command::new("/usr/bin/sips")
                .args(["-z", size, size])
                .arg(&src_png)
                .arg("--out")
                .arg(iconset_dir.join(filename))
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .status()
                .ok()?;
            if !status.success() {
                return None;
            }
        }
        let status = std::process::Command::new("/usr/bin/iconutil")
            .args(["-c", "icns"])
            .arg(&iconset_dir)
            .arg("-o")
            .arg(dst_icns)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .ok()?;
        (status.success() && dst_icns.is_file()).then_some(())
    })()
    .is_some();
    let _ = std::fs::remove_dir_all(&tmp_dir);
    ok
}

#[allow(dead_code)]
fn extract_icns_png(path: &Path, bytes: &[u8]) -> Option<Vec<u8>> {
    let png = extract_largest_png(bytes).map(|tile| downscale_png_if_needed(&tile, UI_ICON_MAX_PX));
    #[cfg(target_os = "macos")]
    let png = png.or_else(|| sips_icns_to_png(path));
    #[cfg(not(target_os = "macos"))]
    let _ = path;
    png
}

#[allow(dead_code)]
fn icns_path_data_url(path: &Path) -> Option<String> {
    if path.extension().and_then(|e| e.to_str()) != Some("icns") {
        return None;
    }
    if std::fs::metadata(path).ok()?.len() > MAX_ICON_BYTES {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    let png = extract_icns_png(path, &bytes)?;
    Some(format!("data:image/png;base64,{}", base64_encode(&png)))
}

#[allow(dead_code)]
fn icns_data_url(name: &str, dirs: &[PathBuf]) -> Option<String> {
    if !is_valid_icon_name(name) {
        return None;
    }
    for dir in dirs {
        let Some(path) = icns_file_in(dir, name) else {
            continue;
        };
        let Ok(meta) = std::fs::metadata(&path) else {
            continue;
        };
        if meta.len() > MAX_ICON_BYTES {
            continue;
        }
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        let Some(png) = extract_icns_png(&path, &bytes) else {
            continue;
        };
        return Some(format!("data:image/png;base64,{}", base64_encode(&png)));
    }
    None
}

#[allow(dead_code)]
fn macos_icns_dirs(name: &str) -> Vec<PathBuf> {
    let mut bases = vec![PathBuf::from("/Applications"), PathBuf::from("/System/Applications")];
    if let Some(home) = dirs::home_dir() {
        bases.push(home.join("Applications"));
    }
    bases
        .into_iter()
        .map(|b| b.join(format!("{name}.app/Contents/Resources")))
        .collect()
}

#[cfg(target_os = "linux")]
fn platform_icon_data_url(name: &str) -> Option<String> {
    icon_data_url(name, &icon_dirs())
}

#[cfg(target_os = "macos")]
fn platform_icon_data_url(name: &str) -> Option<String> {
    // macOS discovery stores icons as absolute .icns (or .app bundle) paths, not theme names.
    if name.contains('/') {
        let path = Path::new(name);
        if path.extension().and_then(|e| e.to_str()) == Some("app") {
            let png = render_app_bundle_png(path)?;
            return Some(format!("data:image/png;base64,{}", base64_encode(&png)));
        }
        return icns_path_data_url(path);
    }
    icns_data_url(name, &macos_icns_dirs(name))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn platform_icon_data_url(_name: &str) -> Option<String> {
    None
}

// FNV-1a: stable across toolchains, unlike DefaultHasher — cache keys must not
// change when Rust is upgraded, or existing files orphan forever (no eviction).
fn cache_key(name: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in name.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x00000100000001b3);
    }
    h
}

// Icon names may contain '/' and '.' (macOS stores absolute .app/.icns paths),
// so filenames are hashed, never derived from the name.
fn disk_cache_file(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{:016x}", cache_key(name)))
}

#[derive(PartialEq, Debug)]
enum DiskCacheEntry {
    Hit(String),
    Miss,
    Absent,
}

fn read_disk_cache(dir: &Path, name: &str) -> DiskCacheEntry {
    let path = disk_cache_file(dir, name);
    let mtime = match std::fs::metadata(&path).ok().and_then(|m| m.modified().ok()) {
        Some(m) => m,
        None => return DiskCacheEntry::Absent,
    };
    let elapsed = mtime.elapsed().map_or(true, |e| e > CACHE_TTL);
    if elapsed {
        return DiskCacheEntry::Absent;
    }
    match std::fs::read_to_string(&path) {
        Ok(contents) if contents.is_empty() => {
            if mtime.elapsed().map_or(true, |e| e > MISS_TTL) {
                DiskCacheEntry::Absent
            } else {
                DiskCacheEntry::Miss
            }
        }
        Ok(contents) => DiskCacheEntry::Hit(contents),
        Err(_) => DiskCacheEntry::Absent,
    }
}

// Atomic rename so a partial write never sticks as a cached miss; the pid+seq
// tmp name keeps concurrent resolves of the same icon from interleaving writes.
// An empty file encodes a miss — data URLs are never empty.
fn write_disk_cache(dir: &Path, name: &str, value: Option<&str>) {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let key = format!("{:016x}", cache_key(name));
    let path = dir.join(&key);
    let tmp = dir.join(format!(
        "{key}-{}-{}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    if std::fs::write(&tmp, value.unwrap_or("")).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return;
    }
    if std::fs::rename(&tmp, &path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

static NAME_LOCKS: OnceLock<Mutex<HashMap<String, Arc<Mutex<()>>>>> = OnceLock::new();

fn name_lock(name: &str) -> Arc<Mutex<()>> {
    NAME_LOCKS
        .get_or_init(Default::default)
        .lock()
        .unwrap()
        .entry(name.to_string())
        .or_default()
        .clone()
}

fn resolve_app_icon(name: &str) -> Option<String> {
    let cache = ICON_CACHE.get_or_init(Default::default);
    if let Some(hit) = cache.lock().unwrap().get(name) {
        return hit.clone();
    }
    // Single-flight: concurrent first-time callers for one name wait here, so
    // the platform resolve and the disk write happen at most once per launch.
    let lock = name_lock(name);
    let _guard = lock.lock().unwrap();
    if let Some(hit) = cache.lock().unwrap().get(name) {
        return hit.clone();
    }
    let dir = crate::paths::icon_cache_dir().ok();
    if let Some(dir) = &dir {
        match read_disk_cache(dir, name) {
            DiskCacheEntry::Hit(url) => {
                cache.lock().unwrap().insert(name.to_string(), Some(url.clone()));
                return Some(url);
            }
            DiskCacheEntry::Miss => {
                // Do not pin misses in memory either: a newly installed app
                // should resolve on the next request, not at process exit.
                return None;
            }
            DiskCacheEntry::Absent => {}
        }
    }
    let result = platform_icon_data_url(name);
    if let Some(dir) = &dir {
        write_disk_cache(dir, name, result.as_deref());
    }
    if let Some(url) = &result {
        cache.lock().unwrap().insert(name.to_string(), Some(url.clone()));
    }
    result
}

/// Decoded PNG bytes of a resolved app icon; SVG-only or unresolved icons
/// yield None (callers fall back to the shield-only tray icon).
pub(crate) fn resolve_app_icon_png(name: &str) -> Option<Vec<u8>> {
    let url = resolve_app_icon(name)?;
    base64_decode(url.strip_prefix("data:image/png;base64,")?)
}

// Async so the icon-tree walk never runs on Tauri's main thread (sync commands
// block window events and IPC — that was the UI lock-up).
#[tauri::command]
pub async fn get_app_icon(name: String) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || resolve_app_icon(&name))
        .await
        .unwrap_or(None)
}

#[cfg(test)]
mod tests {
    use super::{
        base64_decode, base64_encode, disk_cache_file, extract_largest_png,
        icns_data_url, icns_path_data_url, icon_data_url, name_lock, read_disk_cache,
        resolve_app_icon, resolve_app_icon_png, write_disk_cache, DiskCacheEntry, ICON_CACHE,
        PNG_MAGIC,
    };
    use std::path::PathBuf;
    use std::sync::Arc;

    fn tmp_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("srt-icons-test-{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn base64_known_vectors() {
        assert_eq!(base64_encode(b""), "");
        assert_eq!(base64_encode(b"f"), "Zg==");
        assert_eq!(base64_encode(b"fo"), "Zm8=");
        assert_eq!(base64_encode(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64_encode(&[0xff, 0xd8, 0xff]), "/9j/");
    }

    #[test]
    fn base64_decode_inverts_encode_and_rejects_garbage() {
        assert_eq!(base64_decode("").as_deref(), Some(&b""[..]));
        assert_eq!(base64_decode("Zg==").as_deref(), Some(&b"f"[..]));
        assert_eq!(base64_decode("Zm8=").as_deref(), Some(&b"fo"[..]));
        assert_eq!(base64_decode("Zm9vYmFy").as_deref(), Some(&b"foobar"[..]));
        assert_eq!(
            base64_decode("/9j/").as_deref(),
            Some(&[0xffu8, 0xd8, 0xff][..])
        );
        assert_eq!(base64_decode("Zg"), None); // length not a multiple of 4
        assert_eq!(base64_decode("Z!=="), None); // invalid char
        assert_eq!(base64_decode("Zg=A"), None); // '=' not trailing
        assert_eq!(base64_decode("===="), None); // all-pad chunk
        assert_eq!(base64_decode("A==="), None); // three pads are never canonical
    }

    #[test]
    fn resolve_app_icon_png_only_accepts_png_data_urls() {
        ICON_CACHE
            .get_or_init(Default::default)
            .lock()
            .unwrap()
            .insert(
                "tray-svg-icon".to_string(),
                Some("data:image/svg+xml;base64,PHN2Zy8+".to_string()),
            );
        ICON_CACHE
            .get_or_init(Default::default)
            .lock()
            .unwrap()
            .insert(
                "tray-png-icon".to_string(),
                Some(format!(
                    "data:image/png;base64,{}",
                    base64_encode(&[1, 2, 3])
                )),
            );
        assert_eq!(resolve_app_icon_png("tray-svg-icon"), None);
        assert_eq!(resolve_app_icon_png("tray-png-icon"), Some(vec![1, 2, 3]));
        assert_eq!(resolve_app_icon_png("tray-missing-icon"), None);
        // Don't leak keys into the process-global cache for other tests.
        let mut cache = ICON_CACHE.get_or_init(Default::default).lock().unwrap();
        cache.remove("tray-svg-icon");
        cache.remove("tray-png-icon");
    }

    #[test]
    fn finds_svg_before_png() {
        let dir = tmp_dir("svg-png");
        std::fs::create_dir_all(dir.join("theme/48x48/apps")).unwrap();
        std::fs::create_dir_all(dir.join("theme/scalable/apps")).unwrap();
        std::fs::write(dir.join("theme/48x48/apps/foo.png"), b"png").unwrap();
        std::fs::write(dir.join("theme/scalable/apps/foo.svg"), b"<svg/>").unwrap();
        let url = icon_data_url("foo", &[dir]).expect("svg should be found");
        assert!(url.starts_with("data:image/svg+xml;base64,"));
    }

    #[test]
    fn finds_png_when_svg_missing() {
        let dir = tmp_dir("png-only");
        std::fs::create_dir_all(dir.join("theme/48x48/apps")).unwrap();
        std::fs::write(dir.join("theme/48x48/apps/foo.png"), b"png").unwrap();
        let url = icon_data_url("foo", &[dir]).expect("png should be found");
        assert!(url.starts_with("data:image/png;base64,"));
    }

    #[test]
    fn ignores_files_beyond_depth_3() {
        let dir = tmp_dir("too-deep");
        std::fs::create_dir_all(dir.join("a/b/c/d")).unwrap();
        std::fs::write(dir.join("a/b/c/d/foo.svg"), b"<svg/>").unwrap();
        assert!(icon_data_url("foo", &[dir]).is_none());
    }

    #[test]
    fn rejects_path_traversal_names() {
        let dir = tmp_dir("traversal");
        assert!(icon_data_url("../../etc/passwd", &[dir.clone()]).is_none());
        assert!(icon_data_url("..", &[dir.clone()]).is_none());
        assert!(icon_data_url("", &[dir]).is_none());
    }

    #[test]
    fn unknown_name_is_none_even_with_decoys() {
        let dir = tmp_dir("unknown");
        std::fs::write(dir.join("other.svg"), b"<svg/>").unwrap();
        std::fs::write(dir.join("other.png"), b"png").unwrap();
        assert!(icon_data_url("definitely-not-an-icon", &[dir]).is_none());
    }

    #[test]
    fn picks_matching_name_among_decoys() {
        let dir = tmp_dir("match-among-decoys");
        std::fs::write(dir.join("aaa.svg"), b"<svg/>").unwrap();
        std::fs::write(dir.join("foo.svg"), b"<svg/>").unwrap();
        let url = icon_data_url("foo", &[dir]).expect("foo.svg");
        assert!(url.starts_with("data:image/svg+xml;base64,"));
    }

    #[test]
    fn oversize_files_are_skipped() {
        let dir = tmp_dir("oversize");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("huge.svg"), vec![b'a'; 3 * 1024 * 1024]).unwrap();
        assert!(icon_data_url("huge", &[dir]).is_none());
    }

    #[test]
    fn oversize_svg_falls_back_to_png() {
        let dir = tmp_dir("oversize-fallback");
        std::fs::write(dir.join("foo.svg"), vec![b'a'; 3 * 1024 * 1024]).unwrap();
        std::fs::write(dir.join("foo.png"), b"png").unwrap();
        let url = icon_data_url("foo", &[dir]).expect("png fallback");
        assert!(url.starts_with("data:image/png;base64,"));
    }

    fn synthetic_icns(tile_len: usize) -> Vec<u8> {
        let mut out = b"icns????".to_vec();
        out.extend(PNG_MAGIC);
        out.extend(vec![0u8; tile_len]);
        out.extend(b"IEND\xaeB`\x82");
        out
    }

    #[test]
    fn extract_largest_png_prefers_bigger_tile() {
        let data = [synthetic_icns(8), synthetic_icns(64), synthetic_icns(16)].concat();
        let got = extract_largest_png(&data).expect("png tile");
        assert_eq!(got.len(), 8 + 64 + 8);
        assert!(got.ends_with(b"IEND\xaeB`\x82"));
    }

    #[test]
    fn extract_largest_png_none_without_magic() {
        assert!(extract_largest_png(b"icns????no tiles here").is_none());
    }

    #[test]
    fn icns_data_url_extracts_embedded_png() {
        let dir = tmp_dir("icns");
        std::fs::write(dir.join("foo.icns"), synthetic_icns(32)).unwrap();
        let url = icns_data_url("foo", &[dir]).expect("data url from icns");
        assert!(url.starts_with("data:image/png;base64,"));
    }

    #[test]
    fn icns_data_url_none_without_icns_file() {
        let dir = tmp_dir("icns-missing");
        assert!(icns_data_url("foo", &[dir]).is_none());
    }

    #[test]
    fn icns_path_data_url_reads_embedded_png() {
        let dir = tmp_dir("icns-path");
        let path = dir.join("foo.icns");
        std::fs::write(&path, synthetic_icns(32)).unwrap();
        let url = icns_path_data_url(&path).expect("data url from icns path");
        assert!(url.starts_with("data:image/png;base64,"));
    }

    #[test]
    fn icns_path_data_url_rejects_non_icns_oversize_and_missing() {
        let dir = tmp_dir("icns-path-neg");
        std::fs::write(dir.join("foo.png"), b"png").unwrap();
        assert!(icns_path_data_url(&dir.join("foo.png")).is_none());
        std::fs::write(dir.join("huge.icns"), synthetic_icns(3 * 1024 * 1024)).unwrap();
        assert!(icns_path_data_url(&dir.join("huge.icns")).is_none());
        assert!(icns_path_data_url(&dir.join("missing.icns")).is_none());
    }

    #[test]
    fn data_url_shape() {
        let dir = tmp_dir("data-url");
        std::fs::write(dir.join("foo.svg"), b"<svg/>").unwrap();
        let url = icon_data_url("foo", &[dir]).expect("data url");
        assert!(url.starts_with("data:image/svg+xml;base64,"));
    }

    #[test]
    fn cache_roundtrip_returns_cached_url() {
        let dir = tmp_dir("cache-hit");
        write_disk_cache(&dir, "foo", Some("data:image/png;base64,AA"));
        assert_eq!(
            read_disk_cache(&dir, "foo"),
            DiskCacheEntry::Hit("data:image/png;base64,AA".to_string())
        );
    }

    #[test]
    fn cache_stores_miss_as_empty_file() {
        let dir = tmp_dir("cache-miss");
        write_disk_cache(&dir, "gone", None);
        assert_eq!(read_disk_cache(&dir, "gone"), DiskCacheEntry::Miss);
    }

    #[test]
    fn write_cache_creates_missing_dir() {
        let dir = tmp_dir("cache-new-dir").join("nested");
        write_disk_cache(&dir, "foo", Some("data:image/svg+xml;base64,AA"));
        assert_eq!(
            read_disk_cache(&dir, "foo"),
            DiskCacheEntry::Hit("data:image/svg+xml;base64,AA".to_string())
        );
    }

    #[test]
    fn cache_filename_is_hashed_and_stays_inside_dir() {
        let dir = tmp_dir("cache-names");
        for name in ["../../etc/passwd", "/Applications/Foo.app"] {
            let file = disk_cache_file(&dir, name);
            assert!(file.starts_with(&dir));
            let file_name = file.file_name().unwrap().to_string_lossy();
            assert_eq!(file_name.len(), 16);
            assert!(file_name.chars().all(|c| c.is_ascii_hexdigit()));
        }
        assert_ne!(disk_cache_file(&dir, "foo"), disk_cache_file(&dir, "bar"));
    }

    #[test]
    fn expired_cache_entry_is_ignored() {
        // set_times is inherent on File (no platform trait needed).
        use std::fs::FileTimes;
        let dir = tmp_dir("cache-expired");
        write_disk_cache(&dir, "old", Some("data:image/png;base64,AA"));
        let stale = std::time::SystemTime::now() - std::time::Duration::from_secs(31 * 86400);
        let times = FileTimes::new().set_modified(stale);
        std::fs::File::options()
            .write(true)
            .open(disk_cache_file(&dir, "old"))
            .unwrap()
            .set_times(times)
            .unwrap();
        assert_eq!(read_disk_cache(&dir, "old"), DiskCacheEntry::Absent);
        write_disk_cache(&dir, "fresh", Some("data:image/png;base64,BB"));
        assert!(matches!(
            read_disk_cache(&dir, "fresh"),
            DiskCacheEntry::Hit(_)
        ));
    }

    #[test]
    fn name_lock_is_shared_per_name() {
        assert!(Arc::ptr_eq(&name_lock("foo"), &name_lock("foo")));
        assert!(!Arc::ptr_eq(&name_lock("foo"), &name_lock("bar")));
    }

    #[test]
    fn concurrent_resolve_of_same_name_is_consistent() {
        let a = std::thread::spawn(|| resolve_app_icon("concurrent-foo"));
        let b = std::thread::spawn(|| resolve_app_icon("concurrent-foo"));
        assert_eq!(a.join().unwrap(), b.join().unwrap());
    }

    #[test]
    fn downscale_png_shrinks_large_and_keeps_small() {
        let mk_png = |w: u32, h: u32| -> Vec<u8> {
            let img = image::RgbaImage::from_pixel(w, h, image::Rgba([10, 20, 30, 255]));
            let mut cur = std::io::Cursor::new(Vec::new());
            img.write_to(&mut cur, image::ImageFormat::Png).unwrap();
            cur.into_inner()
        };

        let large = mk_png(128, 128);
        let shrunk = super::downscale_png_if_needed(&large, super::UI_ICON_MAX_PX);
        let decoded = image::load_from_memory(&shrunk).unwrap();
        assert!(decoded.width() <= 64 && decoded.height() <= 64);

        let small = mk_png(32, 32);
        let kept = super::downscale_png_if_needed(&small, super::UI_ICON_MAX_PX);
        assert_eq!(kept, small);
    }
}

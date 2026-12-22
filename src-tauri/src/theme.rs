use serde::Serialize;
use std::str::FromStr;
#[cfg(not(target_os = "macos"))]
use std::fs;
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tauri::utils::config::Color;

// Mirror the light/dark defaults in src/app.css so the native window and the
// webview agree before the page paints.
const LIGHT_WINDOW_BACKGROUND: Color = Color(244, 244, 245, 255);
const DARK_WINDOW_BACKGROUND: Color = Color(11, 14, 18, 255);

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ThemePalette {
    pub background: Option<String>,
    pub foreground: Option<String>,
    pub card: Option<String>,
    pub border: Option<String>,
    pub muted: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SystemTheme {
    pub color_scheme: String,
    pub accent_color: Option<String>,
    pub source: String,
    pub palette: Option<ThemePalette>,
}

pub fn normalize_hex_color(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.len() != 7 || !s.starts_with('#') {
        return None;
    }
    if !s.bytes().skip(1).all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(s.to_ascii_lowercase())
}

fn parse_rgb_csv(raw: &str) -> Option<String> {
    let mut parts = raw.trim().split(',').map(|p| p.trim().parse::<u8>().ok());
    let r = parts.next()??;
    let g = parts.next()??;
    let b = parts.next()??;
    // Allow optional 4th alpha component found in some kdeglobals entries, reject 5+
    let _alpha = parts.next();
    if parts.next().is_some() {
        return None;
    }
    Some(format!("#{r:02x}{g:02x}{b:02x}"))
}

fn hex_is_dark(hex: &str) -> bool {
    let Some(norm) = normalize_hex_color(hex) else {
        return true;
    };
    let r = u8::from_str_radix(&norm[1..3], 16).unwrap_or(0) as f64;
    let g = u8::from_str_radix(&norm[3..5], 16).unwrap_or(0) as f64;
    let b = u8::from_str_radix(&norm[5..7], 16).unwrap_or(0) as f64;
    let luma = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    luma < 128.0
}

pub fn resolve_palette_color_scheme(
    background: Option<&str>,
    portal_scheme: Option<String>,
    gsettings_scheme: Option<String>,
) -> String {
    if let Some(bg) = background {
        if normalize_hex_color(bg).is_some() {
            return if hex_is_dark(bg) { "dark" } else { "light" }.to_string();
        }
    }
    portal_scheme
        .or(gsettings_scheme)
        .unwrap_or_else(|| "dark".to_string())
}

pub fn parse_omarchy_colors_toml(content: &str) -> Option<(Option<String>, ThemePalette)> {
    let table: toml::Table = toml::from_str(content).ok()?;
    let get_hex = |key: &str| {
        table
            .get(key)
            .and_then(|v| v.as_str())
            .and_then(normalize_hex_color)
    };

    let accent = get_hex("accent").or_else(|| get_hex("color4"));
    let background = get_hex("background");
    let foreground = get_hex("foreground");
    let color0 = get_hex("color0");
    let border = get_hex("color8");

    // Only reuse ANSI color0 as card/muted surface if its dark/light polarity matches background.
    // On light terminal themes, ANSI color0 is often near-black and would clash with dark text.
    let safe_color0 = match (&background, &color0) {
        (Some(bg), Some(c0)) if hex_is_dark(bg) == hex_is_dark(c0) => Some(c0.clone()),
        (None, Some(c0)) => Some(c0.clone()),
        _ => None,
    };

    let card = safe_color0.clone().or_else(|| background.clone());
    let muted = safe_color0;

    if accent.is_none() && background.is_none() && foreground.is_none() {
        return None;
    }

    Some((
        accent,
        ThemePalette {
            background,
            foreground,
            card,
            border,
            muted,
        },
    ))
}

pub fn parse_kdeglobals_colors(content: &str) -> Option<(Option<String>, ThemePalette)> {
    let mut section = String::new();
    let mut accent: Option<String> = None;
    let mut background: Option<String> = None;
    let mut foreground: Option<String> = None;
    let mut card: Option<String> = None;
    let mut border: Option<String> = None;

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].to_string();
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();

        match (section.as_str(), key) {
            ("General", "AccentColor") => {
                if let Some(hex) = parse_rgb_csv(val) {
                    accent = Some(hex);
                }
            }
            ("Colors:Window", "BackgroundNormal") => background = parse_rgb_csv(val),
            ("Colors:Window", "ForegroundNormal") => foreground = parse_rgb_csv(val),
            ("Colors:Window", "BackgroundAlternate") => card = parse_rgb_csv(val),
            ("Colors:Window", "DecorationFocus") => {
                if accent.is_none() {
                    accent = parse_rgb_csv(val);
                }
            }
            ("Colors:View", "BackgroundAlternate") => {
                if border.is_none() {
                    border = parse_rgb_csv(val);
                }
            }
            _ => {}
        }
    }

    if accent.is_none() && background.is_none() && foreground.is_none() {
        return None;
    }

    Some((
        accent,
        ThemePalette {
            background,
            foreground,
            card: card.clone(),
            border,
            muted: card,
        },
    ))
}

pub fn parse_portal_color_scheme(output: &str) -> Option<String> {
    if output.contains("uint32 1") {
        Some("dark".to_string())
    } else if output.contains("uint32 2") {
        Some("light".to_string())
    } else {
        None
    }
}

pub fn parse_portal_accent_color(output: &str) -> Option<String> {
    let start = output.rfind('(')?;
    let end = output[start..].find(')')? + start;
    let inner = &output[start + 1..end];
    let nums: Vec<f64> = inner
        .split(',')
        .filter_map(|part| part.trim().parse::<f64>().ok())
        .collect();
    if nums.len() != 3 || nums.iter().any(|n| !n.is_finite() || *n < 0.0 || *n > 1.0) {
        return None;
    }
    let to_byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Some(format!(
        "#{:02x}{:02x}{:02x}",
        to_byte(nums[0]),
        to_byte(nums[1]),
        to_byte(nums[2])
    ))
}

fn run_cmd_with_timeout(program: &str, args: &[&str], timeout: Duration) -> Option<String> {
    let mut child = Command::new(program)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;

    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                let mut buf = String::new();
                if let Some(mut stdout) = child.stdout.take() {
                    let _ = stdout.read_to_string(&mut buf);
                }
                return Some(buf);
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    return None;
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            Err(_) => {
                let _ = child.kill();
                return None;
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn query_portal_appearance(timeout: Duration) -> (Option<String>, Option<String>) {
    let raw_scheme = run_cmd_with_timeout(
        "gdbus",
        &[
            "call",
            "--session",
            "--dest",
            "org.freedesktop.portal.Desktop",
            "--object-path",
            "/org/freedesktop/portal/desktop",
            "--method",
            "org.freedesktop.portal.Settings.Read",
            "org.freedesktop.appearance",
            "color-scheme",
        ],
        timeout,
    );

    // If the first portal probe failed or timed out, skip the second to avoid stacking delays.
    let Some(scheme_out) = raw_scheme else {
        return (None, None);
    };

    let portal_scheme = parse_portal_color_scheme(&scheme_out);
    let portal_accent = run_cmd_with_timeout(
        "gdbus",
        &[
            "call",
            "--session",
            "--dest",
            "org.freedesktop.portal.Desktop",
            "--object-path",
            "/org/freedesktop/portal/desktop",
            "--method",
            "org.freedesktop.portal.Settings.Read",
            "org.freedesktop.appearance",
            "accent-color",
        ],
        timeout,
    )
    .and_then(|out| parse_portal_accent_color(&out));

    (portal_scheme, portal_accent)
}

/// Map `defaults read -g AppleAccentColor` values to standard macOS accent hex colors.
/// Unset / unknown values fall back to macOS Blue (`#007aff`).
#[cfg(any(target_os = "macos", test))]
pub fn parse_macos_accent_color(raw: Option<&str>) -> String {
    match raw.map(str::trim) {
        Some("-1") => "#8e8e93", // Graphite
        Some("0") => "#ff3b30",  // Red
        Some("1") => "#ff9500",  // Orange
        Some("2") => "#ffcc00",  // Yellow
        Some("3") => "#34c759",  // Green
        Some("4") => "#007aff",  // Blue
        Some("5") => "#af52de",  // Purple
        Some("6") => "#ff2d55",  // Pink
        _ => "#007aff",
    }
    .to_string()
}

pub fn detect_system_theme() -> SystemTheme {
    #[cfg(target_os = "macos")]
    {
        let dark = run_cmd_with_timeout(
            "defaults",
            &["read", "-g", "AppleInterfaceStyle"],
            Duration::from_millis(500),
        )
        .map(|s| s.trim().eq_ignore_ascii_case("dark"))
        .unwrap_or(false);

        let accent_raw = run_cmd_with_timeout(
            "defaults",
            &["read", "-g", "AppleAccentColor"],
            Duration::from_millis(500),
        );

        return SystemTheme {
            color_scheme: if dark { "dark" } else { "light" }.to_string(),
            accent_color: Some(parse_macos_accent_color(accent_raw.as_deref())),
            source: "macos".to_string(),
            palette: None,
        };
    }

    #[cfg(not(target_os = "macos"))]
    {
        let timeout = Duration::from_millis(600);

        // Fast path: check local native theme palette files first before spawning D-Bus/CLI probes.
        if let Some(cfg_dir) = dirs::config_dir() {
            let omarchy_path = cfg_dir.join("omarchy/current/theme/colors.toml");
            if let Ok(content) = fs::read_to_string(&omarchy_path) {
                if let Some((accent, palette)) = parse_omarchy_colors_toml(&content) {
                    let scheme =
                        resolve_palette_color_scheme(palette.background.as_deref(), None, None);
                    return SystemTheme {
                        color_scheme: scheme,
                        accent_color: accent,
                        source: "omarchy".to_string(),
                        palette: Some(palette),
                    };
                }
            }

            let kde_path = cfg_dir.join("kdeglobals");
            if let Ok(content) = fs::read_to_string(&kde_path) {
                if let Some((accent, palette)) = parse_kdeglobals_colors(&content) {
                    let scheme =
                        resolve_palette_color_scheme(palette.background.as_deref(), None, None);
                    return SystemTheme {
                        color_scheme: scheme,
                        accent_color: accent,
                        source: "kde".to_string(),
                        palette: Some(palette),
                    };
                }
            }
        }

        let (portal_scheme, portal_accent) = query_portal_appearance(timeout);

        let gsettings_scheme = if portal_scheme.is_none() {
            run_cmd_with_timeout(
                "gsettings",
                &["get", "org.gnome.desktop.interface", "color-scheme"],
                timeout,
            )
            .and_then(|out| {
                let lower = out.to_ascii_lowercase();
                if lower.contains("dark") {
                    Some("dark".to_string())
                } else if lower.contains("light") || lower.contains("default") {
                    Some("light".to_string())
                } else {
                    None
                }
            })
        } else {
            None
        };

        let source = if portal_scheme.is_some() || portal_accent.is_some() {
            "xdg-portal"
        } else if gsettings_scheme.is_some() {
            "gsettings"
        } else {
            "default"
        };

        SystemTheme {
            color_scheme: resolve_palette_color_scheme(None, portal_scheme, gsettings_scheme),
            accent_color: portal_accent,
            source: source.to_string(),
            palette: None,
        }
    }
}

/// Background color for the native window while the webview loads, mirroring
/// the frontend's `--background` resolution so startup never flashes white.
pub fn initial_window_background(theme_mode: &str, theme: &SystemTheme) -> Color {
    let palette_background = if theme_mode == "system-full" {
        theme
            .palette
            .as_ref()
            .and_then(|p| p.background.as_deref())
            .and_then(normalize_hex_color)
    } else {
        None
    };
    if let Some(hex) = palette_background.as_deref() {
        if let Ok(color) = Color::from_str(hex) {
            return color;
        }
    }
    let is_dark = match theme_mode {
        "light" => false,
        "dark" => true,
        _ => palette_background
            .as_deref()
            .map(hex_is_dark)
            .unwrap_or(theme.color_scheme == "dark"),
    };
    if is_dark {
        DARK_WINDOW_BACKGROUND
    } else {
        LIGHT_WINDOW_BACKGROUND
    }
}

#[tauri::command]
pub async fn get_system_theme() -> SystemTheme {
    tauri::async_runtime::spawn_blocking(detect_system_theme)
        .await
        .unwrap_or(SystemTheme {
            color_scheme: "dark".to_string(),
            accent_color: None,
            source: "fallback".to_string(),
            palette: None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_macos_accent_color_known_and_default() {
        assert_eq!(parse_macos_accent_color(None), "#007aff");
        assert_eq!(parse_macos_accent_color(Some("-1")), "#8e8e93");
        assert_eq!(parse_macos_accent_color(Some("0")), "#ff3b30");
        assert_eq!(parse_macos_accent_color(Some("1")), "#ff9500");
        assert_eq!(parse_macos_accent_color(Some("2")), "#ffcc00");
        assert_eq!(parse_macos_accent_color(Some("3")), "#34c759");
        assert_eq!(parse_macos_accent_color(Some("4")), "#007aff");
        assert_eq!(parse_macos_accent_color(Some("5")), "#af52de");
        assert_eq!(parse_macos_accent_color(Some("6")), "#ff2d55");
        assert_eq!(parse_macos_accent_color(Some("unknown")), "#007aff");
    }

    #[test]
    fn test_reject_invalid_hex_color() {
        assert_eq!(normalize_hex_color("#3b82f6"), Some("#3b82f6".to_string()));
        assert_eq!(normalize_hex_color("#AABBCC"), Some("#aabbcc".to_string()));
        assert_eq!(normalize_hex_color("not-a-color"), None);
        assert_eq!(normalize_hex_color("#12345"), None);
        assert_eq!(normalize_hex_color("#zzzzzz"), None);
        assert_eq!(normalize_hex_color("rgb(0,0,0); color: red"), None);
    }

    #[test]
    fn test_parse_omarchy_colors_toml() {
        let sample = r##"
accent = "#7aa2f7"
background = "#1a1b26"
foreground = "#c0caf5"
color0 = "#15161e"
color8 = "#414868"
"##;
        let (accent, palette) =
            parse_omarchy_colors_toml(sample).expect("valid colors.toml should parse");
        assert_eq!(accent.as_deref(), Some("#7aa2f7"));
        assert_eq!(palette.background.as_deref(), Some("#1a1b26"));
        assert_eq!(palette.foreground.as_deref(), Some("#c0caf5"));
        assert_eq!(palette.card.as_deref(), Some("#15161e"));
        assert_eq!(palette.border.as_deref(), Some("#414868"));
    }

    #[test]
    fn test_parse_kdeglobals_colors() {
        let sample = r#"
[General]
AccentColor=61,174,233

[Colors:Window]
BackgroundNormal=35,38,41
ForegroundNormal=239,240,241
BackgroundAlternate=49,54,59
"#;
        let (accent, palette) =
            parse_kdeglobals_colors(sample).expect("valid kdeglobals should parse");
        assert_eq!(accent.as_deref(), Some("#3daee9"));
        assert_eq!(palette.background.as_deref(), Some("#232629"));
        assert_eq!(palette.foreground.as_deref(), Some("#eff0f1"));
        assert_eq!(palette.card.as_deref(), Some("#31363b"));
    }

    #[test]
    fn test_parse_portal_color_scheme_and_accent() {
        assert_eq!(
            parse_portal_color_scheme("(<<uint32 1>>,)"),
            Some("dark".to_string())
        );
        assert_eq!(
            parse_portal_color_scheme("(<<uint32 2>>,)"),
            Some("light".to_string())
        );
        assert_eq!(parse_portal_color_scheme("(<<uint32 0>>,)"), None);

        assert_eq!(
            parse_portal_accent_color("(<<(0.23137255, 0.50980392, 0.96470588)>>,)"),
            Some("#3b82f6".to_string())
        );
    }

    #[test]
    fn test_omarchy_dark_background_beats_gsettings_default_scheme() {
        let scheme = resolve_palette_color_scheme(
            Some("#1a1b26"),
            None,
            Some("light".to_string()),
        );
        assert_eq!(scheme, "dark");

        let light_scheme = resolve_palette_color_scheme(
            Some("#fafafa"),
            Some("dark".to_string()),
            None,
        );
        assert_eq!(light_scheme, "light");
    }

    #[test]
    fn test_initial_window_background_follows_theme_mode() {
        let plain = SystemTheme {
            color_scheme: "light".to_string(),
            accent_color: None,
            source: "test".to_string(),
            palette: None,
        };
        assert_eq!(
            initial_window_background("light", &plain),
            Color(244, 244, 245, 255)
        );
        assert_eq!(
            initial_window_background("dark", &plain),
            Color(11, 14, 18, 255)
        );

        let dark_scheme = SystemTheme {
            color_scheme: "dark".to_string(),
            ..plain.clone()
        };
        // system-full without a palette falls back to the reported scheme.
        assert_eq!(
            initial_window_background("system-full", &dark_scheme),
            Color(11, 14, 18, 255)
        );
        // system-accent never overrides the background, only the scheme default applies.
        assert_eq!(
            initial_window_background("system-accent", &dark_scheme),
            Color(11, 14, 18, 255)
        );
    }

    #[test]
    fn test_initial_window_background_uses_palette_background_for_system_full() {
        let with_palette = |background: &str| SystemTheme {
            color_scheme: "light".to_string(),
            accent_color: None,
            source: "test".to_string(),
            palette: Some(ThemePalette {
                background: Some(background.to_string()),
                foreground: None,
                card: None,
                border: None,
                muted: None,
            }),
        };
        assert_eq!(
            initial_window_background("system-full", &with_palette("#1a1b26")),
            Color(26, 27, 38, 255)
        );
        assert_eq!(
            initial_window_background("system-full", &with_palette("#fafafa")),
            Color(250, 250, 250, 255)
        );
        // An invalid palette hex must not panic and must fall back to the scheme.
        assert_eq!(
            initial_window_background("system-full", &with_palette("not-a-color")),
            Color(244, 244, 245, 255)
        );
    }

    #[test]
    fn test_omarchy_light_theme_does_not_use_dark_color0_as_card() {
        let sample = r##"
accent = "#2563eb"
background = "#fafafa"
foreground = "#18181b"
color0 = "#15161e"
color8 = "#71717a"
"##;
        let (_accent, palette) =
            parse_omarchy_colors_toml(sample).expect("light colors.toml should parse");
        assert_eq!(palette.background.as_deref(), Some("#fafafa"));
        assert_ne!(
            palette.card.as_deref(),
            Some("#15161e"),
            "dark ANSI color0 must not be used as card surface on a light theme"
        );
        assert_ne!(
            palette.muted.as_deref(),
            Some("#15161e"),
            "dark ANSI color0 must not be used as muted surface on a light theme"
        );
    }
}

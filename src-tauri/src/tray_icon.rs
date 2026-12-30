//! Tray icon rasterizer: draws the 32x32 shield and status dot into RGBA.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayState {
    Idle,
    Strict,
    Balanced,
    Attention,
    Bypassed,
}

fn blend_pixel(buf: &mut [u8], x: i32, y: i32, rgba: [u8; 4]) {
    if !(0..32).contains(&x) || !(0..32).contains(&y) {
        return;
    }
    let idx = ((y as usize) * 32 + (x as usize)) * 4;
    buf[idx..idx + 4].copy_from_slice(&rgba);
}

/// Pointy-top regular hexagon distance metric (circumradius = 1 at edges along Y,
/// scaled by 2/sqrt(3) along X so all 6 sides are equidistant from the origin).
fn hex_radius(dx: f32, dy: f32) -> f32 {
    (dx.abs() * 1.1547005).max(dx.abs() * 0.57735027 + dy.abs())
}

pub(crate) const VAULT_FG: [u8; 4] = [235, 238, 245, 255];
const VAULT_FG_TOP: [u8; 4] = [215, 224, 240, 255];
const VAULT_FG_LEFT: [u8; 4] = [170, 180, 198, 255];
const DOT_OUTLINE: [u8; 4] = [18, 20, 26, 255];
const UPDATE_BADGE_COLOR: [u8; 4] = [59, 130, 246, 255]; // Blue

fn state_dot_color(state: TrayState) -> Option<[u8; 4]> {
    match state {
        TrayState::Idle => None,
        TrayState::Strict => Some([34, 197, 94, 255]),     // Green
        TrayState::Balanced => Some([59, 130, 246, 255]),  // Blue
        TrayState::Attention => Some([245, 158, 11, 255]), // Amber
        TrayState::Bypassed => Some([239, 68, 68, 255]),   // Red
    }
}

fn draw_status_dot(buf: &mut [u8], color: [u8; 4], cx: f32, cy: f32, r: f32, outline: f32) {
    for y in 0..32i32 {
        for x in 0..32i32 {
            let dx = x as f32 - cx;
            let dy = y as f32 - cy;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= r {
                blend_pixel(buf, x, y, color);
            } else if dist <= outline {
                blend_pixel(buf, x, y, DOT_OUTLINE);
            }
        }
    }
}

fn isometric_accent_color(accent: [u8; 3], dx: f32, dy: f32) -> [u8; 4] {
    let factor = if dy < 0.0 && dx.abs() * 0.57735027 < -dy {
        0.9
    } else if dx < 0.0 {
        0.65
    } else {
        1.0
    };
    [
        (accent[0] as f32 * factor).round().clamp(0.0, 255.0) as u8,
        (accent[1] as f32 * factor).round().clamp(0.0, 255.0) as u8,
        (accent[2] as f32 * factor).round().clamp(0.0, 255.0) as u8,
        255,
    ]
}

fn sample_vault_pixel(
    px: f32,
    py: f32,
    state: TrayState,
    accent: Option<[u8; 3]>,
) -> Option<[u8; 4]> {
    let dx = px - 15.5;
    let dy = py - 15.5;
    let r = hex_radius(dx, dy);

    // Diagonal slash across the vault when bypassed
    if state == TrayState::Bypassed && (dx - dy).abs() < 1.8 && r <= 12.8 {
        return None;
    }

    // Outer hexagonal chamber ring
    if (10.0..=12.6).contains(&r) {
        return Some(VAULT_FG);
    }

    // Inner vault cube/hex
    match state {
        TrayState::Idle => {
            if let Some(rgb) = accent {
                if r <= 6.2 {
                    return Some(isometric_accent_color(rgb, dx, dy));
                }
            } else if (4.4..=6.2).contains(&r) {
                return Some(VAULT_FG);
            }
        }
        TrayState::Strict => {
            if r <= 6.2 {
                // Dark lock notch inside the core so Strict is distinct without color
                if dx.abs() <= 1.8 && dy.abs() <= 1.8 {
                    return Some([24, 24, 27, 255]);
                }
                return Some(match accent {
                    Some(rgb) => isometric_accent_color(rgb, dx, dy),
                    None => VAULT_FG,
                });
            }
        }
        TrayState::Balanced => {
            if r <= 6.2 {
                if let Some(rgb) = accent {
                    return Some(isometric_accent_color(rgb, dx, dy));
                }
                // Subtle isometric 3-face shading cue
                if dy < 0.0 && dx.abs() * 0.57735027 < -dy {
                    return Some(VAULT_FG_TOP);
                } else if dx < 0.0 {
                    return Some(VAULT_FG_LEFT);
                }
                return Some(VAULT_FG);
            }
        }
        TrayState::Attention => {
            if r <= 6.2 {
                return Some(match accent {
                    Some(rgb) => isometric_accent_color(rgb, dx, dy),
                    None => VAULT_FG,
                });
            }
        }
        TrayState::Bypassed => {}
    }

    None
}

pub fn render_tray_icon_rgba(state: TrayState) -> (Vec<u8>, u32, u32) {
    render_tray_icon_rgba_with_accent(state, None, false)
}

pub fn render_tray_icon_rgba_with_accent(
    state: TrayState,
    accent: Option<[u8; 3]>,
    update_badge: bool,
) -> (Vec<u8>, u32, u32) {
    let mut buf = vec![0u8; 32 * 32 * 4];
    const SUBSAMPLES: [(f32, f32); 4] = [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)];

    for y in 0..32i32 {
        for x in 0..32i32 {
            let mut r_sum = 0f32;
            let mut g_sum = 0f32;
            let mut b_sum = 0f32;
            let mut a_sum = 0f32;
            for (ox, oy) in SUBSAMPLES {
                if let Some(px) = sample_vault_pixel(x as f32 + ox, y as f32 + oy, state, accent) {
                    r_sum += px[0] as f32;
                    g_sum += px[1] as f32;
                    b_sum += px[2] as f32;
                    a_sum += 1.0;
                }
            }
            if a_sum > 0.0 {
                let idx = ((y as usize) * 32 + (x as usize)) * 4;
                buf[idx] = (r_sum / a_sum).round() as u8;
                buf[idx + 1] = (g_sum / a_sum).round() as u8;
                buf[idx + 2] = (b_sum / a_sum).round() as u8;
                buf[idx + 3] = ((a_sum / 4.0) * 255.0).round() as u8;
            }
        }
    }

    // Status dot in bottom-right corner
    if let Some(dot) = state_dot_color(state) {
        draw_status_dot(&mut buf, dot, 25.0, 25.0, 4.3, 5.5);
    }

    // Update badge in the top-right corner; the state dot stays bottom-right.
    if update_badge {
        draw_status_dot(&mut buf, UPDATE_BADGE_COLOR, 25.5, 6.5, 3.0, 4.0);
    }

    (buf, 32, 32)
}

/// Per-app tray icon: the app's icon scaled to 32×32 with the Sandbox-It
/// Isometric Vault hex badge (state-colored dot) in the lower-right corner.
/// No decodable app icon → the plain vault tray icon.
pub(crate) fn render_app_tray_icon(app_png: Option<&[u8]>, state: TrayState) -> (Vec<u8>, u32, u32) {
    let Some(img) = app_png.and_then(|b| image::load_from_memory(b).ok()) else {
        let accent = crate::theme::theme_logo_accent(&crate::settings::load_settings().theme_mode);
        return render_tray_icon_rgba_with_accent(state, accent, false);
    };
    // Preserve aspect: fit inside 32×32, centered on a transparent canvas.
    let scaled = img.thumbnail(32, 32).to_rgba8();
    let (iw, ih) = scaled.dimensions();
    let mut canvas = image::RgbaImage::new(32, 32);
    image::imageops::overlay(&mut canvas, &scaled, ((32 - iw) / 2) as i64, ((32 - ih) / 2) as i64);
    let mut buf = canvas.into_raw();

    // Isometric Vault hex badge, center (25, 25), outer radius 6.5 px with dark outline.
    const CX: f32 = 25.0;
    const CY: f32 = 25.0;
    for y in 15..32i32 {
        for x in 15..32i32 {
            let r = hex_radius(x as f32 - CX, y as f32 - CY);
            if r <= 6.5 {
                blend_pixel(&mut buf, x, y, VAULT_FG);
            } else if r <= 8.0 {
                blend_pixel(&mut buf, x, y, DOT_OUTLINE);
            }
        }
    }

    if let Some(dot) = state_dot_color(state) {
        draw_status_dot(&mut buf, dot, CX, CY, 2.6, 3.6);
    }

    (buf, 32, 32)
}

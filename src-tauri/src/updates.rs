/// "v0.4.1" → "0.4.1"; unprefixed tags pass through unchanged.
pub(crate) fn strip_tag_prefix(tag: &str) -> &str {
    tag.strip_prefix('v').unwrap_or(tag)
}

/// Numeric major.minor.patch compare; unparseable parts count as 0.
fn parse_version(version: &str) -> [u64; 3] {
    let mut parts = [0u64; 3];
    for (i, part) in version.split('.').take(3).enumerate() {
        parts[i] = part.trim().parse().unwrap_or(0);
    }
    parts
}

pub(crate) fn is_newer(candidate: &str, baseline: &str) -> bool {
    parse_version(candidate) > parse_version(baseline)
}

/// Overlay shows once per update: seen empty (first launch) never shows.
pub(crate) fn needs_notes_overlay(seen: &str, current: &str) -> bool {
    !seen.is_empty() && seen != current
}

/// Hidden when the toggle is off, nothing newer exists, or the dismissed
/// version covers `latest` (equals it or is newer).
pub(crate) fn notification_visible(
    update_checks: bool,
    current: &str,
    latest: Option<&str>,
    dismissed: &str,
) -> bool {
    update_checks
        && latest.is_some_and(|l| is_newer(l, current))
        && latest.is_some_and(|l| dismissed != l && !is_newer(dismissed, l))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notification_visible_truth_table() {
        // Toggle off hides everything.
        assert!(!notification_visible(false, "0.4.1", Some("0.4.2"), ""));
        // No latest known hides the banner.
        assert!(!notification_visible(true, "0.4.1", None, ""));
        // Latest must be newer than current.
        assert!(!notification_visible(true, "0.4.2", Some("0.4.2"), ""));
        assert!(!notification_visible(true, "0.4.2", Some("0.4.1"), ""));
        // A dismissed version stays hidden for itself and for anything older.
        assert!(!notification_visible(true, "0.4.1", Some("0.4.2"), "0.4.2"));
        assert!(!notification_visible(true, "0.4.1", Some("0.4.2"), "0.4.3"));
        // Nothing dismissed, newer available: visible.
        assert!(notification_visible(true, "0.4.1", Some("0.4.2"), ""));
        // Dismissed an older version: the newer one shows again.
        assert!(notification_visible(true, "0.4.1", Some("0.4.3"), "0.4.2"));
    }

    #[test]
    fn needs_notes_overlay_cases() {
        // First launch (nothing seen) never shows the overlay.
        assert!(!needs_notes_overlay("", "0.4.1"));
        // Version changed since last seen: show once.
        assert!(needs_notes_overlay("0.4.1", "0.4.2"));
        // Already seen this version: hidden.
        assert!(!needs_notes_overlay("0.4.2", "0.4.2"));
    }

    #[test]
    fn version_comparison_and_tag_prefix() {
        assert!(is_newer("0.4.2", "0.4.1"));
        assert!(!is_newer("0.4.1", "0.4.1"));
        assert!(!is_newer("0.3.9", "0.4.1"));
        // Malformed versions parse as 0.0.0.
        assert!(!is_newer("garbage", "0.0.1"));
        assert!(is_newer("0.0.2", "garbage"));
        assert_eq!(strip_tag_prefix("v0.4.1"), "0.4.1");
        assert_eq!(strip_tag_prefix("0.4.1"), "0.4.1");
    }
}
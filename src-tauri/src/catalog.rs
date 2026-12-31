use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use tauri::Manager;

static CATALOG_CONN: OnceLock<Mutex<Option<(PathBuf, Connection)>>> = OnceLock::new();

use crate::profiles::schema::{AppCategory, AppType, CapabilitiesConfig};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogLookupQuery {
    pub desktop_id: Option<String>,
    pub flatpak_id: Option<String>,
    pub bundle_id: Option<String>,
    pub binary: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogPresetOverride {
    pub summary: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogDefaults {
    pub chromium_proxy_hint: Option<bool>,
    pub working_dir: Option<String>,
    pub extra_allow_write: Vec<String>,
    pub extra_allowed_domains: Vec<String>,
    pub own_data_dirs: Vec<String>,
    pub note: Option<String>,
    pub extra_capabilities: Option<CapabilitiesConfig>,
}

/// payload_json stores authoring keys as snake_case; the JS boundary sees camelCase.
#[derive(Debug, Default, Deserialize)]
struct CatalogPayloadDefaults {
    #[serde(default)]
    chromium_proxy_hint: Option<bool>,
    #[serde(default)]
    working_dir: Option<String>,
    #[serde(default)]
    extra_allow_write: Vec<String>,
    #[serde(default)]
    extra_allowed_domains: Vec<String>,
    #[serde(default)]
    own_data_dirs: Vec<String>,
    #[serde(default)]
    note: Option<String>,
    #[serde(default)]
    extra_capabilities: Option<CapabilitiesConfig>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedCatalogApp {
    pub id: String,
    pub name: String,
    pub category: AppCategory,
    pub app_type: AppType,
    pub tier: String,
    pub defaults: CatalogDefaults,
    pub presets: HashMap<String, CatalogPresetOverride>,
}

/// Mirrors normalizeMatcher in scripts/build-catalog.ts.
fn normalize(kind: &str, value: &str) -> String {
    let mut v = value.trim().to_lowercase();
    if kind == "desktop_id" {
        if let Some(stripped) = v.strip_suffix(".desktop") {
            v = stripped.to_string();
        }
    }
    if kind == "binary" {
        if let Some(idx) = v.rfind('/') {
            v = v[idx + 1..].to_string();
        }
    }
    v
}

#[derive(Debug, Deserialize)]
struct CatalogPayload {
    #[serde(default)]
    defaults: CatalogPayloadDefaults,
    #[serde(default)]
    presets: HashMap<String, CatalogPresetOverride>,
}

struct RawAppRow {
    id: String,
    name: String,
    category: String,
    app_type: String,
    tier: String,
    payload_json: String,
}

fn find_by_matcher(conn: &Connection, kind: &str, value: &str) -> Option<ResolvedCatalogApp> {
    let normalized = normalize(kind, value);
    if normalized.is_empty() {
        return None;
    }
    let raw = match conn.query_row(
        "SELECT a.id, a.name, a.category, a.app_type, a.tier, a.payload_json \
         FROM matchers m JOIN apps a ON a.id = m.app_id \
         WHERE m.kind = ?1 AND m.value = ?2",
        params![kind, normalized],
        |row| {
            Ok(RawAppRow {
                id: row.get(0)?,
                name: row.get(1)?,
                category: row.get(2)?,
                app_type: row.get(3)?,
                tier: row.get(4)?,
                payload_json: row.get(5)?,
            })
        },
    ) {
        Ok(row) => row,
        // A broken database must not look like "no match" in silence.
        Err(rusqlite::Error::QueryReturnedNoRows) => return None,
        Err(err) => {
            eprintln!("sandbox-it: catalog query failed ({kind}={normalized}): {err}");
            return None;
        }
    };

    let payload: CatalogPayload = match serde_json::from_str(&raw.payload_json) {
        Ok(payload) => payload,
        Err(err) => {
            eprintln!("sandbox-it: catalog payload invalid for app {}: {err}", raw.id);
            return None;
        }
    };
    let category = match serde_json::from_str(&format!("\"{}\"", raw.category)) {
        Ok(value) => value,
        Err(err) => {
            eprintln!(
                "sandbox-it: catalog category invalid for app {} ({}): {err}",
                raw.id, raw.category
            );
            return None;
        }
    };
    let app_type = match serde_json::from_str(&format!("\"{}\"", raw.app_type)) {
        Ok(value) => value,
        Err(err) => {
            eprintln!(
                "sandbox-it: catalog app_type invalid for app {} ({}): {err}",
                raw.id, raw.app_type
            );
            return None;
        }
    };
    Some(ResolvedCatalogApp {
        id: raw.id,
        name: raw.name,
        category,
        app_type,
        tier: raw.tier,
        defaults: CatalogDefaults {
            chromium_proxy_hint: payload.defaults.chromium_proxy_hint,
            working_dir: payload.defaults.working_dir,
            extra_allow_write: payload.defaults.extra_allow_write,
            extra_allowed_domains: payload.defaults.extra_allowed_domains,
            own_data_dirs: payload.defaults.own_data_dirs,
            note: payload.defaults.note,
            extra_capabilities: payload.defaults.extra_capabilities,
        },
        presets: payload.presets,
    })
}

pub fn lookup_in_db(conn: &Connection, query: &CatalogLookupQuery) -> Option<ResolvedCatalogApp> {
    // Precedence: desktop_id → flatpak_id → bundle_id → binary.
    for (kind, value) in [
        ("desktop_id", query.desktop_id.as_deref()),
        ("flatpak_id", query.flatpak_id.as_deref()),
        ("bundle_id", query.bundle_id.as_deref()),
        ("binary", query.binary.as_deref()),
    ] {
        let Some(value) = value else { continue };
        if let Some(app) = find_by_matcher(conn, kind, value) {
            return Some(app);
        }
    }
    None
}

pub fn open_catalog_db(db_path: &Path) -> Result<Connection, String> {
    Connection::open_with_flags(db_path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|err| format!("Failed to open catalog database {}: {err}", db_path.display()))
}

#[tauri::command]
pub async fn lookup_catalog_app(
    app: tauri::AppHandle,
    query: CatalogLookupQuery,
) -> Result<Option<ResolvedCatalogApp>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let resource_dir = app
            .path()
            .resource_dir()
            .map_err(|err| format!("Failed to resolve resource dir: {err}"))?;
        // bundle.resources preserves relative paths, so catalog.db ships at $RESOURCE/resources/.
        let mut db_path = resource_dir.join("resources").join("catalog.db");
        if !db_path.is_file() && cfg!(debug_assertions) {
            // Dev fallback: tauri dev doesn't always stage bundle.resources next to the binary.
            db_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/catalog.db");
        }
        if !db_path.is_file() {
            return Err(format!(
                "catalog.db not found at {} (run pnpm catalog:build)",
                db_path.display()
            ));
        }
        let cache = CATALOG_CONN.get_or_init(|| Mutex::new(None));
        let mut guard = cache.lock().unwrap_or_else(|e| e.into_inner());
        let needs_open = guard
            .as_ref()
            .map(|(cached_path, _)| cached_path != &db_path)
            .unwrap_or(true);
        if needs_open {
            let conn = open_catalog_db(&db_path)?;
            *guard = Some((db_path, conn));
        }
        let (_, conn) = guard.as_ref().expect("catalog connection initialized");
        Ok(lookup_in_db(conn, &query))
    })
    .await
    .map_err(|err| format!("lookup_catalog_app worker panicked: {err}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct TempDb {
        path: std::path::PathBuf,
    }

    static TEMP_DB_SEQ: AtomicUsize = AtomicUsize::new(0);

    impl TempDb {
        fn new() -> Self {
            // Clock-based keys collide across parallel tests; PID + counter cannot.
            let seq = TEMP_DB_SEQ.fetch_add(1, Ordering::SeqCst);
            let path = std::env::temp_dir()
                .join(format!("sandbox-it-catalog-{}-{seq}.db", std::process::id()));
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(
                "CREATE TABLE apps (id TEXT PRIMARY KEY, name TEXT NOT NULL, category TEXT NOT NULL, \
                 app_type TEXT NOT NULL, tier TEXT NOT NULL, payload_json TEXT NOT NULL); \
                 CREATE TABLE matchers (kind TEXT NOT NULL, value TEXT NOT NULL, app_id TEXT NOT NULL, \
                 PRIMARY KEY (kind, value));",
            )
            .unwrap();
            conn.execute(
                "INSERT INTO apps VALUES ('firefox', 'Firefox', 'web-browser', 'gui', 'curated', ?1)",
                params![serde_json::json!({
                    "defaults": { "extra_allow_write": [], "extra_allowed_domains": [], "own_data_dirs": ["~/.config/Firefox"] },
                    "presets": {},
                })
                .to_string()],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO matchers VALUES ('desktop_id', 'firefox', 'firefox')",
                params![],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO matchers VALUES ('binary', 'firefox-browser', 'firefox')",
                params![],
            )
            .unwrap();
            Self { path }
        }

        fn conn(&self) -> Connection {
            open_catalog_db(&self.path).expect("temp catalog db should open")
        }
    }

    impl Drop for TempDb {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.path);
        }
    }

    #[test]
    fn test_desktop_id_wins_over_binary() {
        let db = TempDb::new();
        let conn = db.conn();
        let hit = lookup_in_db(
            &conn,
            &CatalogLookupQuery {
                desktop_id: Some("firefox".into()),
                flatpak_id: None,
                bundle_id: None,
                binary: Some("firefox-browser".into()),
            },
        )
        .expect("desktop_id hit");
        assert_eq!(hit.id, "firefox");
        assert_eq!(hit.category, AppCategory::WebBrowser);
        assert_eq!(hit.app_type, AppType::Gui);
    }

    #[test]
    fn test_matcher_values_are_normalized() {
        let db = TempDb::new();
        let conn = db.conn();
        let hit = lookup_in_db(
            &conn,
            &CatalogLookupQuery {
                desktop_id: Some("Firefox.DESKTOP".into()),
                flatpak_id: None,
                bundle_id: None,
                binary: None,
            },
        )
        .expect("normalized desktop id hit");
        assert_eq!(hit.id, "firefox");

        let miss = lookup_in_db(
            &conn,
            &CatalogLookupQuery {
                desktop_id: None,
                flatpak_id: None,
                bundle_id: None,
                binary: Some("/usr/bin/Firefox".into()),
            },
        );
        assert!(miss.is_none(), "basename of unrelated path must not match");
    }

    #[test]
    fn test_flatpak_and_bundle_matchers_and_full_miss() {
        let db = TempDb::new();
        // open_catalog_db is read-only; seed through a writable handle.
        {
            let seed = Connection::open(&db.path).unwrap();
            seed.execute(
                "INSERT INTO apps VALUES ('foo', 'Foo', 'web-browser', 'gui', 'curated', ?1)",
                params![serde_json::json!({
                    "defaults": { "extra_allow_write": [], "extra_allowed_domains": [], "own_data_dirs": [] },
                    "presets": {},
                })
                .to_string()],
            )
            .unwrap();
            seed.execute("INSERT INTO matchers VALUES ('flatpak_id', 'org.foo.app', 'foo')", params![])
                .unwrap();
            seed.execute("INSERT INTO matchers VALUES ('bundle_id', 'com.foo.app', 'foo')", params![])
                .unwrap();
        }
        let conn = db.conn();

        let by_flatpak = lookup_in_db(
            &conn,
            &CatalogLookupQuery {
                desktop_id: None,
                flatpak_id: Some("org.foo.app".into()),
                bundle_id: None,
                binary: None,
            },
        )
        .expect("flatpak_id hit");
        assert_eq!(by_flatpak.id, "foo");

        let by_bundle = lookup_in_db(
            &conn,
            &CatalogLookupQuery {
                desktop_id: None,
                flatpak_id: None,
                bundle_id: Some("com.foo.app".into()),
                binary: None,
            },
        )
        .expect("bundle_id hit");
        assert_eq!(by_bundle.id, "foo");

        let miss = lookup_in_db(
            &conn,
            &CatalogLookupQuery {
                desktop_id: Some("unknown".into()),
                flatpak_id: Some("org.unknown.app".into()),
                bundle_id: Some("com.unknown.app".into()),
                binary: Some("/usr/bin/unknown".into()),
            },
        );
        assert!(miss.is_none(), "all matchers missing must return None");
    }

    #[test]
    fn test_own_data_dirs_flows_through_lookup() {
        let db = TempDb::new();
        let hit = lookup_in_db(
            &db.conn(),
            &CatalogLookupQuery {
                desktop_id: Some("firefox".into()),
                flatpak_id: None,
                bundle_id: None,
                binary: None,
            },
        )
        .expect("firefox hit");
        assert!(hit
            .defaults
            .own_data_dirs
            .iter()
            .any(|p| p == "~/.config/Firefox"));
    }

    #[test]
    fn test_compiled_catalog_db_resolves_curated_entries() {
        let db_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("resources/catalog.db");
        assert!(
            db_path.is_file(),
            "compiled catalog.db expected at {} (run pnpm catalog:build)",
            db_path.display()
        );
        let conn = open_catalog_db(&db_path).unwrap();

        let firefox = lookup_in_db(
            &conn,
            &CatalogLookupQuery {
                desktop_id: Some("firefox".into()),
                flatpak_id: None,
                bundle_id: None,
                binary: None,
            },
        )
        .expect("firefox should be in the curated catalog");
        assert_eq!(firefox.category, AppCategory::WebBrowser);
        assert_eq!(firefox.presets.len(), 0);

        let antigravity = lookup_in_db(
            &conn,
            &CatalogLookupQuery {
                desktop_id: Some("antigravity".into()),
                flatpak_id: None,
                bundle_id: None,
                binary: Some("antigravity".into()),
            },
        )
        .expect("antigravity should be in the curated catalog");
        assert_eq!(antigravity.category, AppCategory::AiAgent);
        assert!(antigravity
            .defaults
            .extra_allow_write
            .iter()
            .any(|p| p == "~/.config/Antigravity"));
        assert_eq!(antigravity.defaults.chromium_proxy_hint, Some(true));
    }
}
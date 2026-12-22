fn main() {
    // Feature flips must re-run this script to regenerate the e2e capability.
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_E2E_TESTING");

    // The playwright plugin is registered only with --features e2e-testing, and
    // a production build fails if a capability references its (uncompiled)
    // permissions — so the capability is generated here, never committed.
    // Only write on content change: tauri dev watches capabilities/ and an
    // unconditional rewrite would loop rebuilds forever.
    let cap = std::path::Path::new("capabilities/e2e-playwright.json");
    let desired = r#"{"identifier":"e2e-playwright","description":"Playwright control, e2e builds only","windows":["main"],"permissions":["playwright:default"]}"#;
    if std::env::var("CARGO_FEATURE_E2E_TESTING").is_ok() {
        let current = std::fs::read_to_string(cap).unwrap_or_default();
        if current != desired {
            std::fs::write(cap, desired).expect("write e2e capability");
        }
    } else {
        let _ = std::fs::remove_file(cap);
    }

    tauri_build::build()
}
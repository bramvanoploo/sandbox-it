# Chrome on macOS — design (approved 2026-12-21)

## Intent

Google Chrome launched through Sandbox-It on macOS crashed immediately (main process aborts, then GPU/renderer helpers). Root cause was confirmed empirically with faithful-config runs; the fix has four parts, each verified necessary and collectively sufficient (browser window opens, zero FATAL lines).

## Goals / non-goals

- Goals: sandboxed Chrome works on macOS; no regression for non-browser GUI apps.
- Non-goals: Firefox/other browsers (same `allow_browser_process` gate applies when their presets need it), Windows (out of scope), weakening the outer seatbelt profile.

## Fixes

1. **Runtime: allow sysctl `kern.hv_vmm_present`** (`sandbox-runtime/src/sandbox/macos-sandbox-utils.ts`). Chromium's `IsVirtualMachine()` PCHECKs this sysctl at startup; denying it aborts the browser outright. Added to the sysctl allowlist (unconditional — any app may read it).
2. **GUI: vendor-nested app-data paths** (`src-tauri/src/profiles/store.rs`, `macos_gui_app_data_paths`). "Google Chrome" keeps its real profile under `~/Library/Application Support/Google/Chrome`; the flat stem grant ("Google Chrome") was wrong. Stem is split on whitespace → `<first>/<rest>` (+ Caches variant) is granted alongside the flat form. Harmless no-op for single-word names and other multi-word apps.
3. **GUI: host Darwin temp dir grant** (`store.rs`, `ensure_runtime_app_data_allow_write`). Chrome's ProcessSingleton socket ignores the runtime's `TMPDIR` override and uses `NSTemporaryDirectory()` → `/var/folders/.../T`; without write access Chrome aborts with "Failed to create socket directory". `std::env::temp_dir()` (trailing `/` trimmed) is granted for all macOS GUI profiles.
4. **GUI: `--no-sandbox` for browsers** (`src-tauri/src/sessions.rs`, `build_sidecar_args`). Chrome's child processes ("Aperitif" helpers) each try to open their own nested sandbox, which seatbelt forbids → GPU process aborts ("GPU process isn't usable. Goodbye."). Appending `--no-sandbox` skips the inner sandbox; the outer seatbelt profile still sandboxes every process (same pattern as Linux `enableWeakerNestedSandbox`). Gated on `profile.sandbox.allow_browser_process == Some(true)` (set by all WebBrowser presets on macOS) so Electron apps like Slack keep their renderer sandbox.

## Decisions

- Grant both flat and nested app-data forms instead of deriving one: the flat form covers apps that really use it; nested covers vendor nesting. Deriving exclusively would silently break hypothetical flat-path apps.
- Temp grant for all macOS GUI profiles, not just browsers: harmless (already user-writable territory) and avoids per-app special-casing; Chromium is the only known consumer.
- `--no-sandbox` gated on the existing capability, not a new flag: presets already express "this app needs browser child processes".

## Tests

- `store.rs`: nested-path assertions (Chrome, multi-word fallback), safety rejection unchanged, `test_gui_app_data_grants_darwin_temp_dir`.
- `sessions.rs`: `test_build_sidecar_args_appends_no_sandbox_for_browser` (browser profile gets the flag, plain profile doesn't).
- Runtime: sysctl allowlist assertion (`macos-seatbelt.test.ts`); full suite 908 pass / 0 fail.
- Empirical: faithful-config run with all four fixes → Chrome window opens, helpers alive, no FATAL lines.

## Left to the builder

None — implementation landed with tests; runtime sidecar rebuilt (x86_64) and verified end-to-end on this machine.

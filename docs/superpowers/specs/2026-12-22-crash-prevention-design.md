# Crash Prevention Design

Prevent users from tuning an app's sandbox into a state where it crashes, fails to
start, or renders nothing — and make that protection apply automatically to apps added
to the catalog later.

## Goal

A profile's editable controls (capability toggles, filesystem deny lists) must not be
able to silently break the app being configured. Where prevention is impossible (an
imported/legacy profile already broken), it must at least be visible.

## Decisions

### 1. Hard breakage → lock the control (UI prevention)

The runtime spec pins two outright breakage modes, both derivable from `appType`:

- `appType: gui` + `capabilities.display` off → macOS: "sandboxed GUI apps launch but
  render no window"; Linux: the Wayland/X11 socket is never bound. The app is dead.
- `appType: tui` or `cli` + `capabilities.pty` off → nothing to run the app in.

The Hardware tab disables the switch so it cannot be turned **off** while it is on
(prevention). These are the only hard locks; everything else is advisory.

### 2. Degradation → warn, never lock

`gpu`, `audioPlayback`, `audioCapture`, `clipboard` off degrade the app but it still
runs. The switch stays enabled; a muted note explains the loss. No lock.

### 3. Own files → two guards

The runtime base is read-only root (`--ro-bind / /`); an app can only *modify* what is
in `allowWrite` and can only *read* what is not `denyRead`-ed. "Own files" is app
identity, split into:

- **Binary (automatic):** the profile stores `target.command`, so the binary's
  directory is derivable (on macOS, the enclosing `.app` bundle). Any `denyRead` entry
  covering it is blocked — the app must read its own program files to start. Not granted
  write (system files are read-only by design).
- **Data/config dirs (declared):** a new catalog field `own_data_dirs` declares the
  app's own data/config directories. These are seeded into `allowWrite` (stay writable)
  **and** protected: any `denyWrite`/`denyRead` entry covering them is blocked.

### 4. `own_data_dirs` is a dedicated field, not `allowWrite` membership

"Own files" is app identity; the catalog is its source of truth. `allowWrite` membership
is configuration — it would over-protect user-added write paths and break for profiles
created outside the catalog. A declared field is precise, extensible, and carries correct
provenance. It rides the existing catalog-delta flow (`extra_allow_write` et al.):
declared in TOML → carried in `payload_json.defaults` → merged at profile creation.

### 5. Visibility for already-broken profiles

Prevention only guards new edits. A profile that is *already* broken (required capability
off, or a deny entry covering own files) gets a visible warning on the Overview tab.

### 6. Future apps get it for free

Capability rules derive from `appType`, which every profile carries → all ~21k generated
apps are covered with no per-app data. App-specific needs ride existing catalog deltas:
`own_data_dirs` (data dirs) and `extra_capabilities` (force capabilities on). No new
runtime concept, no per-app code.

## Out of scope

- Launch-time refusal (deferred by the user; prevention is UI-only).
- Auto-*granting* write access beyond declared `own_data_dirs` (would weaken isolation;
  this feature only prevents revoking, never adds, except the declared own dirs).
- Per-app hand-tuning of capability rules.

## Trust boundary

Catalog deltas are additive and validated (blank entries and wildcards rejected). The
own-file guard is a UI safety net, not a security boundary: it uses conservative path
containment and cannot prove coverage for mid-string globs (it errs toward allowing,
never falsely blocks).
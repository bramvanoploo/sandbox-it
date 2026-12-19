# Fine-Grained Protection Presets Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add fine-grained protection presets so users rarely need manual config: 2 new web-browser presets, and a real open-internet variant for background services (replacing the `api-connected` placeholder).

**Architecture:** Presets are data in `src-tauri/src/profiles/presets.rs` (definitions + `build_preset_sandbox` arms); the frontend iterates them automatically. `scripts/build-catalog.ts` mirrors every preset and is validated against the runtime's Zod schema by `pnpm catalog:build`.

**Tech Stack:** Rust (Tauri backend), Bun/TypeScript (catalog script), Cargo tests.

**Spec:** `docs/superpowers/specs/2026-12-19-fine-grained-presets-design.md`

## Global Constraints

- Every preset must pass the runtime's strict Zod validation (live `srt-sidecar --check-env` test).
- Each category keeps exactly 1 recommended preset; universal credential guardrails (`~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.config/gcloud`, `~/.kube` denyRead, `.env` denyWrite) apply to all presets.
- Open internet is `network.disabled: true` with empty `allowedDomains`; never a `*` wildcard.
- Preset ids are never renamed (existing profiles and catalog entries keep working).

## Review Focus

- New presets must survive the live sidecar schema check (Task 1 test loop covers them automatically).
- `api-connected` keeps its id; profiles referencing it must still resolve (Task 1 test).
- Catalog entries have no `api-connected` overrides, so the mirror change cannot break `catalog:build` (verified by running it in Task 2).

---

### Task 1: Rust presets — new web-browser presets, real `api-connected`, test + doc updates

**Files:**
- Modify: `src-tauri/src/profiles/presets.rs`
- Modify: `docs/profiles.md`

**Interfaces:**
- Consumes: existing `preset()`, `base_filesystem()`, `offline_network()`, `open_internet_network()`, `resolved_folder()`.
- Produces: presets `web-browser/offline-browsing`, `web-browser/mic-only-browsing`, and changed `background-service/api-connected` config — consumed by Task 2's mirror.

- [ ] **Step 1: Update the failing tests in `presets.rs`**

In `test_all_seven_categories_have_valid_presets`: change `(2..=3)` to `(2..=4)` and `assert_eq!(total_presets, 21)` to `23`.
In `test_open_internet_presets_use_network_disabled_true`: add `(AppCategory::WebBrowser, "mic-only-browsing", AppType::Gui)` and `(AppCategory::BackgroundService, "api-connected", AppType::Cli)` to `open_internet_cases`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cd src-tauri && cargo test profiles::presets`
Expected: FAIL (total is 21, api-connected still allowlist network)

- [ ] **Step 3: Add the two web-browser definitions and builder arms**

Definitions in the WebBrowser category (after `meetings-ready`):

```rust
preset(
    "offline-browsing",
    "Offline Browsing",
    "No internet access; Downloads folder writable; mic, camera, and personal home folders blocked.",
    ProtectionLevel::Strict,
    false,
),
preset(
    "mic-only-browsing",
    "Calls, Mic Only",
    "Open internet and microphone for calls, but no camera; personal home folders blocked.",
    ProtectionLevel::Balanced,
    false,
),
```

Builder arms in `build_preset_sandbox`, mirroring `safe-browsing`'s capabilities:
- `offline-browsing`: same capabilities as `safe-browsing`, `network: offline_network()`, `filesystem: base_filesystem(&[folder], true)`.
- `mic-only-browsing`: capabilities = `safe-browsing`'s plus `audio_capture: true` (no `video_capture`), `network: open_internet_network()`, same filesystem.

- [ ] **Step 4: Change `api-connected` to a real open-internet variant**

Definition: label `"Connected Service"`, summary `"Working folder plus open internet for APIs and updates; no display or hardware access."`, `ProtectionLevel::Open`.
Builder arm: `network: open_internet_network()`, capabilities `CapabilitiesConfig::default()`, filesystem unchanged.

- [ ] **Step 5: Update `docs/profiles.md`** — change "(21 total)" to "(23 total)".

- [ ] **Step 6: Run tests to verify they pass**

Run: `cd src-tauri && cargo test profiles::presets`
Expected: PASS (including live sidecar schema check)

- [ ] **Step 7: Commit**

```bash
git add src-tauri/src/profiles/presets.rs docs/profiles.md
git commit -m "feat(presets): add fine-grained web-browser presets and open-internet service preset"
```

---

### Task 2: Catalog mirror — keep `build-catalog.ts` in sync

**Files:**
- Modify: `scripts/build-catalog.ts`

**Interfaces:**
- Consumes: Task 1's preset ids and configs.
- Produces: `PRESET_IDS['web-browser']` and `buildPresetConfig` cases matching Rust.

- [ ] **Step 1: Update `PRESET_IDS['web-browser']`** to `['safe-browsing', 'meetings-ready', 'offline-browsing', 'mic-only-browsing']`.

- [ ] **Step 2: Add the two new cases to `buildPresetConfig`**, mirroring Task 1 exactly (`offlineNetwork()` / `openNetwork()`).

- [ ] **Step 3: Change the `background-service/api-connected` case** to `network: openNetwork()` (was `allowlistNetwork(['localhost', '127.0.0.1'], true)`).

- [ ] **Step 4: Verify catalog build passes**

Run: `pnpm catalog:build`
Expected: succeeds; every entry (including new presets) validated against the runtime schema.

- [ ] **Step 5: Commit**

```bash
git add scripts/build-catalog.ts
git commit -m "feat(catalog): mirror fine-grained presets in catalog builder"
```
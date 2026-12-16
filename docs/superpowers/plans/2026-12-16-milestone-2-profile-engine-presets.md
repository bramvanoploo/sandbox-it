# Milestone 2: Profile Engine, 7 Categories & Tailored Presets Implementation Plan

**Goal:** Implement the Milestone 2 profile engine in Rust and TypeScript: strict `AppProfile` & `SandboxRuntimeConfig` schemas, 7 application categories with 17 tailored protection presets, atomic dual-file storage (`<id>.json` + `<id>.sandbox.json`), Tauri CRUD commands, and typed frontend IPC bindings—verified against `@bramvanoploo/sandbox-runtime` v0.9.1.

**Spec:** `docs/superpowers/specs/2026-12-16-product-ux-and-presets-draft.md` (§2, §3, §6, §8)

## Tasks
1. **Task 1 (`src-tauri/src/profiles/schema.rs`):** `AppProfile` & `SandboxRuntimeConfig` schemas, `validate_profile_id`, `slugify_profile_id`, `serialize_parameters`, `sync_profile_invariants`.
2. **Task 2 (`src-tauri/src/profiles/presets.rs`):** 7 application categories (`AiAgent`, `WebBrowser`, `AudioProduction`, `VideoCreative`, `ProductivityChat`, `CliTool`, `BackgroundService`), 17 tailored presets with universal credential guardrails & `network.disabled` for Open Internet presets, plus live `srt-sidecar` Zod schema validation test.
3. **Task 3 (`src-tauri/src/profiles/store.rs`, `mod.rs`, `lib.rs`):** Atomic dual-file `ProfileStore` (`<id>.json` + `<id>.sandbox.json`) and 7 Tauri CRUD commands.
4. **Task 4 (`src/lib/types/profile.ts`, `src/lib/api/profiles.ts`):** TypeScript interfaces, `serializeParameters`, and `profilesApi` IPC wrappers.

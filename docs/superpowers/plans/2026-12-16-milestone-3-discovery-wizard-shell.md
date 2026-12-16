# Milestone 3: App Discovery, 3-Step Guided Wizard & 5-Tab App Shell Plan

**Goal:** Implement Linux `.desktop` app discovery, `$PATH` & filesystem Tab-autocomplete, native file/folder picker integration (`tauri-plugin-dialog`), Flag + optional Value parameter editing, the 3-step zero-jargon setup wizard, and the Master–Detail 5-tab application shell (`Overview`, `Permissions`, `Prompts`, `Activity`, `Launch`).

**Spec:** `docs/superpowers/specs/2026-12-16-product-ux-and-presets-draft.md` (§1, §2, §5, §6, §7, §8)

## Tasks
1. **Task 1 (`src-tauri/src/discovery.rs`):** Linux XDG `.desktop` entry scanner, `Exec` tokenizer/field-code stripper, `$PATH` & `~`/filesystem command autocomplete, and async Tauri commands (`discover_installed_apps`, `autocomplete_command`).
2. **Task 2 (Frontend API & UI Primitives):** `src/lib/types/discovery.ts`, `src/lib/api/discovery.ts`, `Switch.svelte`, `Input.svelte`, `ParametersEditor.svelte`, `CommandAutocompleteInput.svelte` (Tab-to-accept).
3. **Task 3 (`AddAppWizard.svelte`):** 3-step guided setup wizard (`1. Application` -> `2. Category` -> `3. Protection`) supporting both installed `.desktop` apps and TUI/CLI binaries/scripts.
4. **Task 4 (Master–Detail 5-Tab App Shell):** Searchable sidebar (`Ctrl/Cmd+F`), System & Diagnostics view, empty state, and 5 orthogonal tabs (`OverviewTab`, `PermissionsTab`, `PromptsTab`, `ActivityTab`, `LaunchTab`).

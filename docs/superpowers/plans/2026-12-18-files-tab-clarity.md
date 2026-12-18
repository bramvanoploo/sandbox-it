# Files Tab Clarity & Typed Entries Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make the expert exact/pattern switch self-explanatory and let every Files & folders section accept typed entries (folders, files, wildcards), not just picker picks.

**Architecture:** One component plus one shared prop: `Switch` gains an optional `title`; `profile-edit.ts` gains a pure `appendPathEntry` helper that both the picker and the new typed inputs use; `FilesTab` gets the hint line, the tooltips, and per-section text inputs.

**Tech Stack:** Svelte 5 runes, shadcn-svelte, vitest.

**Spec:** `docs/superpowers/specs/2026-12-18-files-tab-clarity-design.md`

## Global Constraints

- No new dependencies.
- No platform-specific validation of wildcards — the runtime decides expansion; the GUI maps, never re-implements.
- Stored profile shape and child mode unchanged; wildcards typed anywhere are stored as plain strings (literal stays an explicit expert toggle).
- Entries dedupe by path across both entry forms (`entryPath`).
- Copy in the plain voice of the current tab; hint sentences verbatim from the spec's Goals.

## Review Focus

1. Typed text that duplicates an existing entry of either form (plain `~/x` vs `{path:"~/x",literal:true}`) must not create a second row — pinned by Task 1 step 1.
2. Blank or whitespace-only typed input must be a no-op, not an empty entry.
3. Wildcard text must never be stored as a literal entry; only the expert switch changes form.
4. After saving, the switch must read on exactly for literal entries and off for plain ones (round-trip through `cloneProfile`).

---

### Task 1: Clarity copy, typed entries, switch tooltip

**Files:**
- Modify: `src/lib/components/tabs/profile-edit.ts`
- Modify: `src/lib/components/tabs/profile-edit.test.ts`
- Modify: `src/lib/components/ui/switch/Switch.svelte`
- Modify: `src/lib/components/tabs/FilesTab.svelte`

**Interfaces:**
- Consumes: `entryPath`, `cloneProfile`, `persistProfile`, existing `addFolder`/`toggleLiteral` in FilesTab.
- Produces: `appendPathEntry(profile: AppProfile, field: 'allowWrite' | 'denyWrite' | 'denyRead' | 'allowRead', path: string): void` — mutates `profile`, pushes `path` as a plain entry only when no entry with that path exists; FilesTab's `addFolder(field, title)` calls it with the picked or typed value.

- [ ] **Step 1: Write the failing test** in `profile-edit.test.ts`:

```ts
it('appendPathEntry dedupes across entry forms', () => {
  const p = sampleProfile();
  p.sandbox.filesystem.denyRead = [{ path: '~/x', literal: true }];
  appendPathEntry(p, 'denyRead', '~/x');
  expect(p.sandbox.filesystem.denyRead).toHaveLength(1);
  appendPathEntry(p, 'denyRead', '~/y');
  expect(p.sandbox.filesystem.denyRead).toHaveLength(2);
  expect(p.sandbox.filesystem.denyRead[1]).toBe('~/y');
});
```

- [ ] **Step 2: Run to verify failure** — `pnpm test` → FAIL (`appendPathEntry` not exported).
- [ ] **Step 3: Implement** `appendPathEntry` in `profile-edit.ts` exactly as the test defines; make FilesTab's `addFolder` call it instead of inline push/contains logic.
- [ ] **Step 4: Run tests** — `pnpm test` → PASS.
- [ ] **Step 5: Add `title?: string` to `Switch` props** and bind `title={title}` on the button (no behavior change otherwise).
- [ ] **Step 6: FilesTab copy & inputs:**
  - Expert card gains, under its subtitle, verbatim: "Off: wildcards in the path match many paths. On: this path only, exactly as typed."
  - Each per-row switch: `aria-label="Exact match"` and `title="Exact match: use the path as typed, no wildcards"`.
  - Each of the four sections gains an `Input` + Add button next to the folder picker; one `$state` string per section; on submit call `addFolder(field, <per-section title>)` with the typed value (blank/whitespace no-op, trimmed). Placeholders: write sections `~/Downloads, ~/.config/app`; Hidden `~/.ssh, ~/.aws/*`; Visible `~/.ssh`.
  - Hidden hint becomes "The app cannot see these folders at all. Wildcards (*, ?) match many paths here."; Visible hint "Lets the app see a hidden folder again. Wildcards (*, ?) work here."
- [ ] **Step 7: Verify** — `pnpm test && pnpm check` green; svelte-autofixer clean on FilesTab and Switch.
- [ ] **Step 8: Commit** — `git add src/lib && git commit -m "feat(ui): clearer exact-match switch, typed file entries"`.
# Activity Grouping Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Collapse identical activity log entries into one expandable group row with a count, keeping allow/block on the group row only.

**Architecture:** Pure frontend grouping in the Activity tab over the already-filtered list. A new `groupActivity` helper buckets entries by the backend's coalesce signature (`outcome|kind|target|reason|readBlocked`); `ActivityTab.svelte` renders group rows with a chevron, expandable muted children, and the action buttons on the group row. No backend or store changes.

**Tech Stack:** Svelte 5 / TypeScript, vitest.

**Spec:** `docs/superpowers/specs/2026-12-27-activity-grouping-design.md`

## Global Constraints

- No backend (`src-tauri`) changes; no new dependencies.
- Filters (outcome/kind/keyword) keep working per entry, before grouping.
- Linux, WSL2/WSLg and macOS parity — nothing platform-specific.
- Never bump a version or cut a release.
- Frontend tests are vitest (`npm test`); type check is `npm run check`.

## Review Focus

1. Same target with a different `reason` must stay separate rows, not merge. → Task 1, Step 1 test asserts 2 groups.
2. The group counter is the sum of member `count`s (5 events across two rows shows ×5). → Task 1, Step 1.
3. Group order follows `newestFirst`, and members keep time order within a group. → Task 1, Steps 1–2.
4. Keyword filter applies before grouping, so a group shows only its matching members. → Task 1, Step 2 composition test.
5. Allow/Block acts on the group's target and stays disabled while in flight. → Task 1 pins `representative` as the newest member; Task 2 passes it to the existing, unchanged handlers.

---

### Task 1: `groupActivity` helper

**Files:**
- Modify: `src/lib/api/sessions.ts`
- Test: `src/lib/api/sessions.test.ts`

**Interfaces:**
- Consumes: `ActivityEntry` from `$lib/types/session`, `filterAndSortActivity` from this file.
- Produces: `ActivityGroup` interface and `groupActivity(entries: ActivityEntry[], newestFirst: boolean): ActivityGroup[]`.

- [x] **Step 1: Write the failing tests**

In `sessions.test.ts`, add a `dup` fixture of three network entries sharing `target: 'ads.example.com:443'` and `kind: 'network'` — ids 1 and 2 with `reason: 'allowlist'`, `count: 2` and `count: 3`, lastSeen `00:00:01` / `00:00:03`; id 3 with `reason: 'denylist'`, `count: 1`, lastSeen `00:00:01`. Then:

```ts
describe('groupActivity', () => {
  it('merges identical signatures and sums counts', () => {
    const groups = groupActivity(dup, true);
    expect(groups).toHaveLength(2);
    expect(groups[0].count).toBe(5);
    expect(groups[0].entries).toHaveLength(2);
    expect(groups[0].lastSeen).toBe('2026-12-17T00:00:03.000Z');
    expect(groups[0].representative.id).toBe(2);
  });

  it('orders groups by lastSeen newest first', () => {
    const groups = groupActivity(dup, true);
    expect(groups.map((g) => g.representative.id)).toEqual([2, 3]);
    expect(groupActivity(dup, false).map((g) => g.representative.id)).toEqual([3, 2]);
  });

  it('groups only the members that survive filtering', () => {
    const filtered = filterAndSortActivity(dup, {
      outcome: 'all',
      kinds: new Set(['network']),
      keyword: 'allowlist',
      newestFirst: true,
    });
    const groups = groupActivity(filtered, true);
    expect(groups).toHaveLength(1);
    expect(groups[0].count).toBe(5);
    expect(groups[0].entries.map((e) => e.id)).toEqual([2, 1]);
  });
});
```

- [x] **Step 2: Run tests to verify they fail**

Run: `npm test -- src/lib/api/sessions.test.ts`
Expected: FAIL — `groupActivity` is not exported.

- [x] **Step 3: Implement `ActivityGroup` and `groupActivity` in `sessions.ts`**

```ts
export interface ActivityGroup {
  key: string;
  entries: ActivityEntry[];
  count: number;
  lastSeen: string;
  representative: ActivityEntry;
}

export function groupActivity(entries: ActivityEntry[], newestFirst: boolean): ActivityGroup[]
```

Approach: bucket entries into a `Map` keyed by `${outcome}|${kind}|${target}|${reason ?? ''}|${readBlocked === true}`; `count` is the sum of member `count`s; `lastSeen` and `representative` come from the member with the greatest `lastSeen`. Sort the result by `lastSeen` descending when `newestFirst`, ascending otherwise. Members keep their input order.

- [x] **Step 4: Run tests to verify they pass**

Run: `npm test -- src/lib/api/sessions.test.ts`
Expected: PASS

- [x] **Step 5: Commit**

```bash
git add src/lib/api/sessions.ts src/lib/api/sessions.test.ts
git commit -m "group identical activity entries in the API layer"
```

---

### Task 2: Render groups in the Activity tab

**Files:**
- Modify: `src/lib/components/tabs/ActivityTab.svelte`

**Interfaces:**
- Consumes: `groupActivity` and `ActivityGroup` from Task 1.
- Produces: nothing for other tasks (leaf change).

- [x] **Step 1: Render group rows with expandable children**

In `ActivityTab.svelte`:

- Import `groupActivity` and `ChevronDown`, `ChevronRight` from `@lucide/svelte`.
- Replace `visibleEntries` with `const groups = $derived(groupActivity(filteredEntries, newestFirst));` and `const visibleGroups = $derived(groups.slice(0, visibleLimit));`; `remainingCount` over groups. Add `let expanded = new SvelteSet<string>();` keyed by `group.key`.
- Each group row: a flex row with a clickable header (`<button type="button">`, toggles `expanded`) holding the chevron, the existing badges (outcome, kind, `×{group.count}`), `group.representative.target`, and the time/reason/rule line from the representative. The allow/block buttons sit as siblings of the header button (not inside it), shown under the same conditions as today but driven by `group.representative`, and pass it to the existing `applyRule` / `allowPath` unchanged.
- When expanded, render member entries as children: indented (`pl-8`), `text-muted-foreground`, `text-[11px]`, one line each with `new Date(entry.lastSeen).toLocaleTimeString()` plus `×{entry.count}` when `entry.count > 1`. No buttons on children.
- Footer: "Showing {visibleGroups.length} of {groups.length}" with the same Show-more button incrementing `visibleLimit`.
- Empty-state check uses `visibleGroups.length === 0` (keep `entries.length === 0` for the "no events recorded" copy).

- [x] **Step 2: Verify**

Run: `npm run check && npm test`
Expected: PASS; no references to the old per-entry row loop remain.

- [x] **Step 3: Commit**

```bash
git add src/lib/components/tabs/ActivityTab.svelte
git commit -m "render grouped activity rows with expandable entries"
```
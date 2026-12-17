# Deny list for sandbox-it profiles

Date: 2026-12-17 · Status: approved in conversation (user added the exclusivity rule)

## Intent

Let users explicitly deny domains, mirroring the existing allowed-domains feature:
a "Blocked Websites" list in Permissions, and a "Block" button on blocked network
events in Activity, next to the existing "Allow" button.

## Decisions

- **Disjoint lists (user rule):** adding a domain to deny removes it from allow and
  vice versa, in both UI entry points and both Rust rule paths. Runtime precedence
  (deny checked first) stays as a safety net.
- **Event rows:** one button per network row — blocked rows get Allow, allowed rows
  get Block (a blocked row's Block button is meaningless). Both persist the `host:port`
  target and hot-swap the live session, keeping the lists disjoint.
- **Backend:** no schema changes — `deniedDomains` already exists in profile schema
  (Rust + TS), flows into the runtime config via `profile.sandbox.clone()` in
  `store.rs::save`, and hot-swaps via the control-fd full-config line.

## Approaches considered

1. Mirror `allow_blocked_domain` with a `deny_blocked_domain` command + shared pure
   rule-mutation helper. Chosen: matches existing patterns, testable without AppHandle.
2. Precedence-only (no exclusivity): rejected — user wants lists disjoint.
3. Deny list only in Permissions (no event-row button): rejected — user asked for the
   button in the events list.

## Changes

- `src-tauri/src/sessions.rs`: pure `apply_domain_rule` helper (add target, remove from
  the other list, dedupe); `allow_blocked_domain` uses it; new `deny_blocked_domain`
  command + SessionManager method. Unit tests for the helper.
- `src-tauri/src/lib.rs`: register the new command.
- `src/lib/api/sessions.ts`: `denyBlockedDomain`.
- `src/lib/components/tabs/PermissionsTab.svelte`: Blocked Websites list (add/remove,
  same validation as allowed; exclusivity both ways).
- `src/lib/components/tabs/ActivityTab.svelte`: one button per network row (Allow on blocked, Block on allowed).

## Non-goals

- No deny rules for files/ports; no per-event ad-hoc (non-persistent) deny.
- Interstitial ("site doesn't support a secure connection"): left as-is — Chrome's
  HTTPS-upgrade artifact; "Continue to site" lands on the block page (fail-closed).
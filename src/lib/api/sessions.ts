import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { AppCategory, AppProfile } from '$lib/types/profile';
import type {
  ActivityEntry,
  ActivityKind,
  LaunchConflict,
  NavigatePayload,
  OwnDirAllowed,
  PathGrant,
  SessionSummary,
} from '$lib/types/session';

export interface ActivityFilterOptions {
  outcome: 'all' | 'blocked' | 'allowed';
  kinds: Set<ActivityKind>;
  keyword: string;
  newestFirst: boolean;
}

export function filterAndSortActivity(
  entries: ActivityEntry[],
  opts: ActivityFilterOptions,
): ActivityEntry[] {
  const kw = opts.keyword.trim().toLowerCase();

  const filtered = entries.filter((entry) => {
    if (opts.outcome === 'blocked' && entry.outcome !== 'blocked') return false;
    if (opts.outcome === 'allowed' && entry.outcome !== 'allowed') return false;
    if (!opts.kinds.has(entry.kind)) return false;

    if (kw) {
      const haystack = [
        entry.target,
        entry.reason ?? '',
        entry.rule ?? '',
        entry.rawLine,
      ]
        .join(' ')
        .toLowerCase();
      if (!haystack.includes(kw)) return false;
    }

    return true;
  });

  filtered.sort((a, b) => {
    const cmp = a.lastSeen.localeCompare(b.lastSeen) || a.id - b.id;
    return opts.newestFirst ? -cmp : cmp;
  });

  return filtered;
}

export interface ActivityGroup {
  key: string;
  entries: ActivityEntry[];
  count: number;
  lastSeen: string;
  representative: ActivityEntry;
}

export function groupActivity(entries: ActivityEntry[], newestFirst: boolean): ActivityGroup[] {
  const groups = new Map<string, ActivityGroup>();
  for (const entry of entries) {
    // Mirrors the backend coalesce signature (activity.rs); a JSON array keeps
    // `|` inside targets/reasons from colliding with field boundaries.
    const key = JSON.stringify([
      entry.outcome,
      entry.kind,
      entry.target,
      entry.reason ?? '',
      entry.readBlocked === true,
    ]);
    const group = groups.get(key);
    if (group) {
      group.entries.push(entry);
      group.count += entry.count;
      const cmp = entry.lastSeen.localeCompare(group.lastSeen);
      if (cmp > 0 || (cmp === 0 && entry.id > group.representative.id)) {
        group.lastSeen = entry.lastSeen;
        group.representative = entry;
      }
    } else {
      groups.set(key, {
        key,
        entries: [entry],
        count: entry.count,
        lastSeen: entry.lastSeen,
        representative: entry,
      });
    }
  }

  const result = [...groups.values()];
  const byTime = (a: ActivityGroup, b: ActivityGroup) =>
    a.lastSeen.localeCompare(b.lastSeen) || a.representative.id - b.representative.id;
  result.sort((a, b) => (newestFirst ? -byTime(a, b) : byTime(a, b)));
  for (const group of result) {
    group.entries.sort((a, b) =>
      newestFirst
        ? b.lastSeen.localeCompare(a.lastSeen) || b.id - a.id
        : a.lastSeen.localeCompare(b.lastSeen) || a.id - b.id,
    );
  }
  return result;
}

export function mergeActivityBatch(
  existing: ActivityEntry[],
  batch: ActivityEntry[],
  maxEntries = 1000,
): ActivityEntry[] {
  if (batch.length === 0) return existing;
  const next = existing.slice();
  const indexById = new Map<number, number>();
  for (let i = 0; i < next.length; i++) {
    indexById.set(next[i].id, i);
  }
  for (const entry of batch) {
    const idx = indexById.get(entry.id);
    if (idx !== undefined) {
      next[idx] = entry;
    } else {
      indexById.set(entry.id, next.length);
      next.push(entry);
    }
  }
  if (next.length > maxEntries) {
    return next.slice(next.length - maxEntries);
  }
  return next;
}

export const sessionsApi = {
  launchApp: (id: string): Promise<SessionSummary> => invoke('launch_app', { id }),
  stopApp: (id: string): Promise<void> => invoke('stop_app', { id }),
  restartWithPreset: (
    id: string,
    category: AppCategory,
    presetId: string,
  ): Promise<AppProfile> => invoke('restart_with_preset', { id, category, presetId }),
  restartWithCustomPreset: (id: string, presetId: string): Promise<AppProfile> =>
    invoke('restart_with_custom_preset', { id, presetId }),
  restartUnprotected: (id: string): Promise<SessionSummary> =>
    invoke('restart_unprotected', { id }),
  restartApp: (id: string): Promise<SessionSummary> => invoke('restart_app', { id }),
  listSessions: (): Promise<SessionSummary[]> => invoke('list_sessions'),
  listActivity: (profileId: string): Promise<ActivityEntry[]> =>
    invoke('list_activity', { profileId }),
  clearActivity: (profileId: string): Promise<void> =>
    invoke('clear_activity', { profileId }),
  allowBlockedDomain: (
    profileId: string,
    hostPort: string,
    permanent: boolean,
  ): Promise<void> => invoke('allow_blocked_domain', { profileId, hostPort, permanent }),
  allowBlockedPath: (
    profileId: string,
    path: string,
    grant: PathGrant,
  ): Promise<boolean> => invoke('allow_blocked_path', { profileId, path, grant }),
  denyBlockedDomain: (
    profileId: string,
    hostPort: string,
    permanent: boolean,
  ): Promise<void> => invoke('deny_blocked_domain', { profileId, hostPort, permanent }),
  checkLaunchConflicts: (id: string): Promise<LaunchConflict[]> =>
    invoke('check_launch_conflicts', { id }),
  stopLaunchConflicts: (id: string): Promise<void> => invoke('stop_launch_conflicts', { id }),
  installLauncher: (id: string): Promise<AppProfile> => invoke('install_launcher', { id }),
  removeLauncher: (id: string): Promise<AppProfile> => invoke('remove_launcher', { id }),
  takePendingNavigation: (): Promise<NavigatePayload | null> =>
    invoke('take_pending_navigation'),

  onSessionsChanged: (cb: (sessions: SessionSummary[]) => void): Promise<UnlistenFn> =>
    listen<SessionSummary[]>('sandbox-it://sessions-changed', (ev) => cb(ev.payload)),
  onActivityBatch: (cb: (entries: ActivityEntry[]) => void): Promise<UnlistenFn> =>
    listen<ActivityEntry[]>('sandbox-it://activity-batch', (ev) => cb(ev.payload)),
  onOwnDirAllowed: (cb: (allowed: OwnDirAllowed) => void): Promise<UnlistenFn> =>
    listen<OwnDirAllowed>('sandbox-it://own-dir-allowed', (ev) => cb(ev.payload)),
  onProfileUpdated: (cb: (profile: AppProfile) => void): Promise<UnlistenFn> =>
    listen<AppProfile>('sandbox-it://profile-updated', (ev) => cb(ev.payload)),
  onNavigate: (cb: (nav: NavigatePayload) => void): Promise<UnlistenFn> =>
    listen<NavigatePayload>('sandbox-it://navigate', (ev) => cb(ev.payload)),
};

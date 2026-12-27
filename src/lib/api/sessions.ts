import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { AppCategory, AppProfile } from '$lib/types/profile';
import type {
  ActivityEntry,
  ActivityKind,
  AskDecision,
  LaunchConflict,
  NavigatePayload,
  PendingAsk,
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
  listSessions: (): Promise<SessionSummary[]> => invoke('list_sessions'),
  listActivity: (profileId: string): Promise<ActivityEntry[]> =>
    invoke('list_activity', { profileId }),
  clearActivity: (profileId: string): Promise<void> =>
    invoke('clear_activity', { profileId }),
  listPendingAsks: (): Promise<PendingAsk[]> => invoke('list_pending_asks'),
  respondToAsk: (requestId: string, decision: AskDecision): Promise<void> =>
    invoke('respond_to_ask', { requestId, decision }),
  allowBlockedDomain: (
    profileId: string,
    hostPort: string,
    permanent: boolean,
  ): Promise<void> => invoke('allow_blocked_domain', { profileId, hostPort, permanent }),
  allowBlockedPath: (profileId: string, path: string): Promise<void> =>
    invoke('allow_blocked_path', { profileId, path }),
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
  onAskPrompt: (cb: (ask: PendingAsk) => void): Promise<UnlistenFn> =>
    listen<PendingAsk>('sandbox-it://ask-prompt', (ev) => cb(ev.payload)),
  onProfileUpdated: (cb: (profile: AppProfile) => void): Promise<UnlistenFn> =>
    listen<AppProfile>('sandbox-it://profile-updated', (ev) => cb(ev.payload)),
  onNavigate: (cb: (nav: NavigatePayload) => void): Promise<UnlistenFn> =>
    listen<NavigatePayload>('sandbox-it://navigate', (ev) => cb(ev.payload)),
};

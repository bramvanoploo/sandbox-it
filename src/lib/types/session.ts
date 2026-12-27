export type SessionMode = 'sandboxed' | 'bypassed';

export interface SessionSummary {
  profileId: string;
  profileName: string;
  pid: number;
  mode: SessionMode;
  presetId: string;
  startedAt: string;
  blockedCount: number;
  pendingAskCount: number;
}

export interface LaunchConflict {
  pid: number;
  name: string;
}

export type ActivityOutcome = 'blocked' | 'allowed' | 'info';
export type ActivityKind = 'network' | 'files' | 'system' | 'session';

export interface ActivityEntry {
  id: number;
  profileId: string;
  timestamp: string;
  lastSeen: string;
  count: number;
  outcome: ActivityOutcome;
  kind: ActivityKind;
  /** macOS read denials arrive as filesystem events; Allow grants writes only. */
  readBlocked?: boolean;
  target: string;
  reason?: string | null;
  rule?: string | null;
  rawLine: string;
}

export interface NavigatePayload {
  profileId: string;
  tab: 'overview' | 'files' | 'network' | 'hardware' | 'credentials' | 'activity' | 'launch';
}

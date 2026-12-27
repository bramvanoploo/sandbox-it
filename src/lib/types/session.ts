export type SessionMode = 'sandboxed' | 'bypassed';

export interface SessionSummary {
  profileId: string;
  profileName: string;
  pid: number;
  mode: SessionMode;
  presetId: string;
  startedAt: string;
  blockedCount: number;
}

export interface LaunchConflict {
  pid: number;
  name: string;
}

export type ActivityOutcome = 'blocked' | 'allowed' | 'info';
export type ActivityKind = 'network' | 'files' | 'system' | 'session' | 'backend';

export interface ActivityEntry {
  id: number;
  profileId: string;
  timestamp: string;
  lastSeen: string;
  count: number;
  outcome: ActivityOutcome;
  kind: ActivityKind;
  /** Read denial (e.g. macOS Seatbelt file-read-*); the Allow action grants read access for these and write access otherwise. */
  readBlocked?: boolean;
  target: string;
  reason?: string | null;
  rule?: string | null;
  rawLine: string;
}

export interface OwnDirAllowed {
  profileId: string;
  appName: string;
  path: string;
}

export interface NavigatePayload {
  profileId: string;
  tab: 'overview' | 'files' | 'network' | 'hardware' | 'credentials' | 'activity' | 'launch';
}

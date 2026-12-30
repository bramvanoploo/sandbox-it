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

/** What a user-approved Activity grant records: read-only, write, or both. */
export type PathGrant = 'read' | 'write' | 'read_write';

export interface ActivityEntry {
  id: number;
  profileId: string;
  timestamp: string;
  lastSeen: string;
  count: number;
  outcome: ActivityOutcome;
  kind: ActivityKind;
  /** Read denial (e.g. macOS Seatbelt file-read-*). These rows offer a read vs
   * read+write choice; write-blocked rows offer a write grant, or read+write
   * when the path is hidden (no read access). */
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

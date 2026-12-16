import { describe, expect, it } from 'vitest';
import { filterAndSortActivity } from './sessions';
import type { ActivityEntry } from '$lib/types/session';

const sample: ActivityEntry[] = [
  {
    id: 1,
    profileId: 'app1',
    timestamp: '2026-12-17T00:00:01.000Z',
    lastSeen: '2026-12-17T00:00:01.000Z',
    count: 1,
    outcome: 'blocked',
    kind: 'network',
    target: 'ads.example.com:443',
    reason: 'allowlist',
    rule: null,
    rawLine: 'blocked ads.example.com:443',
  },
  {
    id: 2,
    profileId: 'app1',
    timestamp: '2026-12-17T00:00:02.000Z',
    lastSeen: '2026-12-17T00:00:02.000Z',
    count: 1,
    outcome: 'allowed',
    kind: 'network',
    target: 'api.openai.com:443',
    reason: 'allowlist',
    rule: 'api.openai.com:443',
    rawLine: 'allowed api.openai.com:443',
  },
  {
    id: 3,
    profileId: 'app1',
    timestamp: '2026-12-17T00:00:03.000Z',
    lastSeen: '2026-12-17T00:00:03.000Z',
    count: 1,
    outcome: 'blocked',
    kind: 'files',
    target: '/home/user/.ssh/id_rsa',
    reason: null,
    rule: null,
    rawLine: 'read denied',
  },
];

describe('filterAndSortActivity', () => {
  it('filters by outcome, event kind, keyword, and sorts by timestamp', () => {
    const blockedNewest = filterAndSortActivity(sample, {
      outcome: 'blocked',
      kinds: new Set(['network', 'files']),
      keyword: '',
      newestFirst: true,
    });
    expect(blockedNewest.map((e) => e.id)).toEqual([3, 1]);

    const networkSearch = filterAndSortActivity(sample, {
      outcome: 'all',
      kinds: new Set(['network']),
      keyword: 'OPENAI',
      newestFirst: false,
    });
    expect(networkSearch.map((e) => e.id)).toEqual([2]);
  });
});

import { describe, expect, it } from 'vitest';
import { filterAndSortActivity, mergeActivityBatch } from './sessions';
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

describe('mergeActivityBatch', () => {
  it('replaces coalesced entries in place, appends new entries, and caps size', () => {
    const updated: ActivityEntry = {
      ...sample[0],
      count: 4,
      lastSeen: '2026-12-17T00:00:05.000Z',
    };
    const added: ActivityEntry = {
      ...sample[2],
      id: 4,
      target: 'new.example.com:443',
    };
    const merged = mergeActivityBatch(sample, [updated, added], 3);
    expect(merged.map((e) => e.id)).toEqual([2, 3, 4]);
    expect(mergeActivityBatch(sample, [updated, added], 10).find((e) => e.id === 1)?.count).toBe(4);
  });
});

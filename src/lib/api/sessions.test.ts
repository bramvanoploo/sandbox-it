import { describe, expect, it } from 'vitest';
import { filterAndSortActivity, groupActivity, mergeActivityBatch } from './sessions';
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

const dup: ActivityEntry[] = [
  {
    id: 1,
    profileId: 'app1',
    timestamp: '2026-12-17T00:00:01.000Z',
    lastSeen: '2026-12-17T00:00:01.000Z',
    count: 2,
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
    timestamp: '2026-12-17T00:00:03.000Z',
    lastSeen: '2026-12-17T00:00:03.000Z',
    count: 3,
    outcome: 'blocked',
    kind: 'network',
    target: 'ads.example.com:443',
    reason: 'allowlist',
    rule: null,
    rawLine: 'blocked ads.example.com:443',
  },
  {
    id: 3,
    profileId: 'app1',
    timestamp: '2026-12-17T00:00:01.000Z',
    lastSeen: '2026-12-17T00:00:01.000Z',
    count: 1,
    outcome: 'blocked',
    kind: 'network',
    target: 'ads.example.com:443',
    reason: 'denylist',
    rule: null,
    rawLine: 'blocked ads.example.com:443',
  },
];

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

  it('breaks lastSeen ties by representative id, reversed with direction', () => {
    const tie: ActivityEntry[] = [
      { ...dup[0], id: 10, reason: 'allowlist', lastSeen: '2026-12-17T00:00:05.000Z' },
      { ...dup[0], id: 3, reason: 'denylist', lastSeen: '2026-12-17T00:00:05.000Z' },
    ];
    expect(groupActivity(tie, true).map((g) => g.representative.id)).toEqual([10, 3]);
    expect(groupActivity(tie, false).map((g) => g.representative.id)).toEqual([3, 10]);
  });

  it('orders members by time within each group', () => {
    const shuffled = [dup[1], dup[0]];
    expect(groupActivity(shuffled, false)[0].entries.map((e) => e.id)).toEqual([1, 2]);
    expect(groupActivity(shuffled, true)[0].entries.map((e) => e.id)).toEqual([2, 1]);
  });

  it('picks the highest id as representative on equal lastSeen regardless of input order', () => {
    const a: ActivityEntry = {
      ...dup[0],
      id: 4,
      lastSeen: '2026-12-17T00:00:05.000Z',
    };
    const b: ActivityEntry = {
      ...dup[0],
      id: 9,
      lastSeen: '2026-12-17T00:00:05.000Z',
    };
    expect(groupActivity([a, b], true)[0].representative.id).toBe(9);
    expect(groupActivity([b, a], true)[0].representative.id).toBe(9);
  });
});

import { describe, expect, it } from 'vitest';
import { addInferenceRules, inferenceRules, probeAll, rebuildInferenceDomains } from './inference';
import type { InferenceServerEntry } from './types/profile';

const ollamaLocal: InferenceServerEntry = { serverId: 'ollama', host: 'localhost', port: 11434 };
const vllmLan: InferenceServerEntry = { serverId: 'vllm', host: '192.168.1.50', port: 8000 };

describe('inferenceRules', () => {
  it('covers all three loopback forms', () => {
    expect(inferenceRules(ollamaLocal)).toEqual([
      'localhost:11434',
      '127.0.0.1:11434',
      '[::1]:11434',
    ]);
  });

  it('uses host:port for remote hosts', () => {
    expect(inferenceRules(vllmLan)).toEqual(['192.168.1.50:8000']);
  });

  it('treats ::1 as loopback and covers all three forms', () => {
    expect(inferenceRules({ serverId: 'x', host: '::1', port: 8080 })).toEqual([
      'localhost:8080',
      '127.0.0.1:8080',
      '[::1]:8080',
    ]);
  });

  it('normalizes bracketed [::1] and brackets bare IPv6 LAN hosts', () => {
    expect(inferenceRules({ serverId: 'x', host: '[::1]', port: 8080 })).toEqual([
      'localhost:8080',
      '127.0.0.1:8080',
      '[::1]:8080',
    ]);
    expect(inferenceRules({ serverId: 'x', host: 'fd00::1', port: 11434 })).toEqual([
      '[fd00::1]:11434',
    ]);
  });
});

describe('addInferenceRules', () => {
  it('adds the entry rules and dedupes', () => {
    expect(addInferenceRules(['localhost:11434', 'api.openai.com:443'], ollamaLocal)).toEqual([
      'localhost:11434',
      'api.openai.com:443',
      '127.0.0.1:11434',
      '[::1]:11434',
    ]);
  });
});

describe('probeAll', () => {
  it('preserves entry order and rejects become unreachable while others keep their results', async () => {
    const entries: InferenceServerEntry[] = [
      { serverId: 'ollama', host: 'localhost', port: 11434 },
      { serverId: 'vllm', host: '192.168.1.50', port: 8000 },
      { serverId: 'custom', host: 'host.local', port: 9000 },
    ];
    const results = await probeAll(entries, async (host, port) => {
      if (port === 8000) throw new Error('probe failed');
      if (port === 11434) return { reachable: true, detail: 'ollama' };
      return { reachable: false, detail: 'refused' };
    });
    expect(results).toEqual([
      { reachable: true, detail: 'ollama' },
      { reachable: false },
      { reachable: false, detail: 'refused' },
    ]);
  });
});

describe('rebuildInferenceDomains', () => {
  it('first selection replaces the preset loopback trio and keeps cloud rules', () => {
    const domains = ['localhost:11434', '127.0.0.1:1234', 'localhost:8080', 'api.openai.com:443'];
    expect(rebuildInferenceDomains(domains, [], [vllmLan])).toEqual([
      'api.openai.com:443',
      '192.168.1.50:8000',
    ]);
  });

  it('keeps unrelated loopback rules when entries change', () => {
    const domains = [
      'localhost:11434',
      '127.0.0.1:11434',
      'localhost:3000',
      'api.openai.com:443',
    ];
    expect(
      rebuildInferenceDomains(domains, [ollamaLocal], [ollamaLocal, vllmLan]),
    ).toEqual([
      'localhost:11434',
      '127.0.0.1:11434',
      'localhost:3000',
      'api.openai.com:443',
      '[::1]:11434',
      '192.168.1.50:8000',
    ]);
  });

  it('removing an entry removes exactly its rules', () => {
    const domains = ['localhost:11434', '127.0.0.1:11434', 'localhost:3000'];
    expect(rebuildInferenceDomains(domains, [ollamaLocal], [])).toEqual([
      'localhost:3000',
    ]);
  });
});
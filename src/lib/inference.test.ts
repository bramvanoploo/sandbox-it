import { describe, expect, it } from 'vitest';
import {
  addInferenceRules,
  inferenceRules,
  rebuildInferenceDomains,
  removeInferenceRules,
} from './inference';
import type { InferenceServerEntry } from './types/profile';

const ollamaLocal: InferenceServerEntry = { serverId: 'ollama', host: 'localhost', port: 11434 };
const vllmLan: InferenceServerEntry = { serverId: 'vllm', host: '192.168.1.50', port: 8000 };

describe('inferenceRules', () => {
  it('covers both loopback hostname forms', () => {
    expect(inferenceRules(ollamaLocal)).toEqual(['localhost:11434', '127.0.0.1:11434']);
  });

  it('uses host:port for remote hosts', () => {
    expect(inferenceRules(vllmLan)).toEqual(['192.168.1.50:8000']);
  });
});

describe('addInferenceRules', () => {
  it('adds the entry rules and dedupes', () => {
    expect(addInferenceRules(['localhost:11434', 'api.openai.com:443'], ollamaLocal)).toEqual([
      'localhost:11434',
      'api.openai.com:443',
      '127.0.0.1:11434',
    ]);
  });
});

describe('removeInferenceRules', () => {
  it('removes exactly the entry rules', () => {
    expect(
      removeInferenceRules(['localhost:11434', '127.0.0.1:11434', 'api.openai.com:443'], ollamaLocal),
    ).toEqual(['api.openai.com:443']);
  });
});

describe('rebuildInferenceDomains', () => {
  it('replaces loopback rules with entry rules and keeps cloud rules', () => {
    const domains = ['localhost:11434', '127.0.0.1:1234', 'localhost:8080', 'api.openai.com:443'];
    expect(rebuildInferenceDomains(domains, [vllmLan])).toEqual([
      'api.openai.com:443',
      '192.168.1.50:8000',
    ]);
  });
});
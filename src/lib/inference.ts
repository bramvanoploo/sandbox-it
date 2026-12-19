import type { InferenceServerEntry } from './types/profile';

export interface KnownInferenceServer {
  id: string;
  label: string;
  defaultPort: number;
  note?: string;
}

/** Default ports researched 2026-12-19; custom hosts/ports are always editable. */
export const KNOWN_INFERENCE_SERVERS: KnownInferenceServer[] = [
  { id: 'ollama', label: 'Ollama', defaultPort: 11434 },
  { id: 'lmstudio', label: 'LM Studio', defaultPort: 1234 },
  { id: 'llama.cpp', label: 'llama.cpp / llama-swap', defaultPort: 8080 },
  { id: 'vllm', label: 'vLLM', defaultPort: 8000 },
  { id: 'sglang', label: 'SGLang', defaultPort: 30000 },
  { id: 'jan', label: 'Jan', defaultPort: 1337 },
  { id: 'gpt4all', label: 'GPT4All', defaultPort: 4891, note: 'opt-in local server' },
  { id: 'splash', label: 'Splash', defaultPort: 8000, note: 'Apple Silicon only' },
  { id: 'tabbyapi', label: 'TabbyAPI', defaultPort: 5000 },
  { id: 'koboldcpp', label: 'KoboldCpp', defaultPort: 5001 },
  { id: 'localai', label: 'LocalAI', defaultPort: 8080 },
  { id: 'tgi', label: 'TGI', defaultPort: 8080 },
  { id: 'mlx', label: 'MLX', defaultPort: 8080, note: 'macOS' },
];

const LOOPBACK_HOSTS = new Set(['localhost', '127.0.0.1', '::1']);

export function inferenceRules(entry: InferenceServerEntry): string[] {
  return LOOPBACK_HOSTS.has(entry.host)
    ? [`localhost:${entry.port}`, `127.0.0.1:${entry.port}`]
    : [`${entry.host}:${entry.port}`];
}

export function addInferenceRules(domains: string[], entry: InferenceServerEntry): string[] {
  const next = [...domains];
  for (const rule of inferenceRules(entry)) {
    if (!next.includes(rule)) next.push(rule);
  }
  return next;
}

export function removeInferenceRules(domains: string[], entry: InferenceServerEntry): string[] {
  const rules = new Set(inferenceRules(entry));
  return domains.filter((d) => !rules.has(d));
}

function isLoopbackRule(rule: string): boolean {
  return rule.startsWith('localhost:') || rule.startsWith('127.0.0.1:') || rule.startsWith('::1');
}

/** Replacement semantics matching creation: drop loopback rules, re-add entry rules. */
export function rebuildInferenceDomains(
  domains: string[],
  entries: InferenceServerEntry[],
): string[] {
  let next = domains.filter((d) => !isLoopbackRule(d));
  for (const entry of entries) next = addInferenceRules(next, entry);
  return next;
}
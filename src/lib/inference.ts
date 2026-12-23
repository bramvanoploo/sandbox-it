import type { ProbeResult } from './api/inference';
import type { InferenceServerEntry } from './types/profile';

export interface KnownInferenceServer {
  id: string;
  label: string;
  defaultPort: number;
  note?: string;
}

/** Default ports researched 2026-12-19; custom hosts/ports are always editable. */
export const KNOWN_INFERENCE_SERVERS: KnownInferenceServer[] = [
  { id: 'strata', label: 'Strata', defaultPort: 8080 },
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

/** Agents locked to their vendor's cloud models — custom inference servers are dead config. */
export const LOCKED_INFERENCE_APP_IDS = new Set([
  'antigravity',
  'antigravity-cli',
  'antigravity-ide',
  'cursor',
  'cursor-cli',
  'copilot-cli',
  'github-copilot-app',
  'gemini',
  'gemini-cli',
  'kiro',
]);

const LOOPBACK_HOSTS = new Set(['localhost', '127.0.0.1', '::1']);

export function probeAll(
  entries: InferenceServerEntry[],
  probe: (host: string, port: number) => Promise<ProbeResult>,
): Promise<ProbeResult[]> {
  return Promise.all(
    entries.map((e) => probe(e.host, e.port).catch(() => ({ reachable: false }))),
  );
}

export function inferenceRules(entry: InferenceServerEntry): string[] {
  const bare = entry.host.trim().replace(/^\[/, '').replace(/\]$/, '');
  if (LOOPBACK_HOSTS.has(bare)) {
    return [`localhost:${entry.port}`, `127.0.0.1:${entry.port}`, `[::1]:${entry.port}`];
  }
  const formattedHost = bare.includes(':') ? `[${bare}]` : bare;
  return [`${formattedHost}:${entry.port}`];
}

export function addInferenceRules(domains: string[], entry: InferenceServerEntry): string[] {
  const next = [...domains];
  for (const rule of inferenceRules(entry)) {
    if (!next.includes(rule)) next.push(rule);
  }
  return next;
}

export function isLoopbackRule(rule: string): boolean {
  // Runtime parser requires brackets for IPv6 + port; bare `::1` (no port) also valid.
  return (
    rule.startsWith('localhost:') ||
    rule.startsWith('127.0.0.1:') ||
    rule.startsWith('[::1]:') ||
    rule.startsWith('::1')
  );
}

/** Per-entry replacement: drop rules belonging to removed entries, add rules for new ones.
 * The first selection also replaces the preset's loopback trio, matching creation. */
export function rebuildInferenceDomains(
  domains: string[],
  old: InferenceServerEntry[],
  next: InferenceServerEntry[],
): string[] {
  const oldRules = new Set(old.flatMap(inferenceRules));
  const newRules = new Set(next.flatMap(inferenceRules));
  let result = domains.filter((d) => {
    if (old.length === 0 && next.length > 0 && isLoopbackRule(d)) return false;
    return !oldRules.has(d) || newRules.has(d);
  });
  for (const entry of next) result = addInferenceRules(result, entry);
  return result;
}
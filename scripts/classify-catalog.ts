#!/usr/bin/env bun
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import {
  CATEGORIES,
  loadCatalogEntries,
  normalizeMatcher,
  resolveEntryConfigs,
  validateEntry,
  type MatcherKind,
} from './build-catalog';
import type { Candidate } from './ingest-catalog-sources';

const LLM_URL = process.env.LLM_URL ?? 'http://10.0.0.205:8080/v1';
const LLM_MODEL = process.env.LLM_MODEL ?? 'qwen4-35b-a3b-ukisai-gsq-rco-iq3_xxs';
const LLM_CONCURRENCY = Number(process.env.LLM_CONCURRENCY ?? 2);
const BATCH_SIZE = 10;

export interface Classification {
  id: string;
  category: string;
  app_type: string;
  defaults?: Record<string, unknown>;
}

export type CallLLM = (system: string, user: string) => Promise<string>;

export interface BatchResult {
  candidate: Candidate;
  status: 'accepted' | 'quarantined';
  entry?: Record<string, unknown>;
  errors?: string[];
}

const SYSTEM_PROMPT = `You classify applications for a sandbox manager catalog.
Categories (pick exactly one): ${CATEGORIES.join(', ')}.
app_type: one of gui, tui, cli.
Rules:
- Use the exact ids given; never invent or alter ids.
- defaults: only include keys you are confident about — working_dir (string path), extra_allow_write (array of paths), extra_allowed_domains (array of domains), note (short string). Never include extra_capabilities or chromium_proxy_hint. Omit defaults entirely when nothing is warranted.
- cli-tool for command-line programs, background-service for daemons/services, desktop-utility for small GUI helpers.
Return ONLY a JSON array with one object per input item: {"id": string, "category": string, "app_type": string, "defaults": object (optional)}. No prose, no markdown.`;

export function buildPrompt(batch: Candidate[]): { system: string; user: string } {
  const lines = batch.map(
    (c, i) =>
      `${i + 1}. id=${c.id} | name=${c.name} | summary=${c.summary.slice(0, 200)} | source=${c.source}`,
  );
  return {
    system: SYSTEM_PROMPT,
    user: `Classify these ${batch.length} apps:\n${lines.join('\n')}`,
  };
}

export function parseBatchResponse(text: string): Classification[] {
  const stripped = text.replace(/```(?:json)?/gi, '').trim();
  const parsed = JSON.parse(stripped) as unknown;
  return (Array.isArray(parsed) ? parsed : [parsed]) as Classification[];
}

export function assembleEntry(candidate: Candidate, c: Classification): Record<string, unknown> {
  const entry: Record<string, unknown> = {
    id: candidate.id,
    name: candidate.name,
    category: c.category,
    app_type: c.app_type,
    tier: 'generated',
    match: candidate.flatpakId ? { flatpak_ids: [candidate.flatpakId] } : { binaries: [candidate.binary] },
  };
  if (c.defaults && Object.keys(c.defaults).length > 0) entry.defaults = c.defaults;
  return entry;
}

export function entryToToml(entry: Record<string, unknown>): string {
  const lines: string[] = [];
  const sections: Array<[string, Record<string, unknown>]> = [];
  for (const [key, value] of Object.entries(entry)) {
    if (key === 'match' || key === 'defaults') {
      sections.push([key, value as Record<string, unknown>]);
    } else {
      lines.push(`${key} = ${tomlScalar(value)}`);
    }
  }
  for (const [name, table] of sections) {
    const sub: Array<[string, Record<string, unknown>]> = [];
    const scalars: string[] = [];
    for (const [key, value] of Object.entries(table)) {
      if (typeof value === 'object' && value !== null && !Array.isArray(value)) {
        sub.push([`${name}.${key}`, value as Record<string, unknown>]);
      } else {
        scalars.push(`${key} = ${tomlScalar(value)}`);
      }
    }
    lines.push('', `[${name}]`, ...scalars);
    for (const [subName, subTable] of sub) {
      lines.push('', `[${subName}]`, ...Object.entries(subTable).map(([k, v]) => `${k} = ${tomlScalar(v)}`));
    }
  }
  return `${lines.join('\n')}\n`;
}

function tomlScalar(value: unknown): string {
  if (typeof value === 'string') return JSON.stringify(value);
  if (typeof value === 'boolean') return value ? 'true' : 'false';
  if (Array.isArray(value)) return `[${value.map(tomlScalar).join(', ')}]`;
  throw new Error(`unsupported TOML value: ${typeof value}`);
}

const KIND_BY_TABLE: Record<string, MatcherKind> = {
  desktop_ids: 'desktop_id',
  flatpak_ids: 'flatpak_id',
  bundle_ids: 'bundle_id',
  binaries: 'binary',
};

function matcherKey(table: string, value: string): string {
  const kind = KIND_BY_TABLE[table];
  return `${kind}:${normalizeMatcher(kind, value)}`;
}

export function checkIncrementalCollision(entry: Record<string, unknown>, seen: Map<string, string>): string | null {
  const match = entry.match as Record<string, string[]> | undefined;
  if (!match) return null;
  for (const [table, values] of Object.entries(match)) {
    for (const value of values ?? []) {
      const key = matcherKey(table, value);
      const existing = seen.get(key);
      if (existing) return `matcher '${key}' collides between '${existing}' and '${String(entry.id)}'`;
    }
  }
  return null;
}

export function addSeen(entry: Record<string, unknown>, seen: Map<string, string>): void {
  const match = entry.match as Record<string, string[]> | undefined;
  if (!match) return;
  for (const [table, values] of Object.entries(match)) {
    for (const value of values ?? []) seen.set(matcherKey(table, value), String(entry.id));
  }
}

export function validateCandidate(entry: Record<string, unknown>, seen: Map<string, string>): string[] {
  const errors = validateEntry(entry);
  if (errors.length) return errors;
  const collision = checkIncrementalCollision(entry, seen);
  if (collision) return [collision];
  const { errors: gateErrors } = resolveEntryConfigs(entry as Parameters<typeof resolveEntryConfigs>[0]);
  return gateErrors;
}

export async function classifyBatch(batch: Candidate[], callLLM: CallLLM, seen: Map<string, string>): Promise<BatchResult[]> {
  const { system, user } = buildPrompt(batch);
  let classifications: Classification[];
  try {
    classifications = parseBatchResponse(await callLLM(system, user));
  } catch (err) {
    return batch.map((candidate) => ({
      candidate,
      status: 'quarantined' as const,
      errors: [`model output unparsable: ${String(err)}`],
    }));
  }

  const results: BatchResult[] = [];
  for (const candidate of batch) {
    const first = classifications.find((c) => c?.id === candidate.id);
    let entry = first ? assembleEntry(candidate, first) : undefined;
    let errors = entry ? validateCandidate(entry, seen) : ['no classification returned for this id'];

    if (errors.length > 0) {
      // One retry with the validation errors echoed back.
      const retrySystem = `${system}\nYour previous answer failed validation: ${errors.join('; ')}`;
      const retryUser = `Classify this app again:\nid=${candidate.id} | name=${candidate.name} | summary=${candidate.summary.slice(0, 200)} | source=${candidate.source}`;
      try {
        const fixed = parseBatchResponse(await callLLM(retrySystem, retryUser));
        const second = fixed.find((c) => c?.id === candidate.id);
        const retryEntry = second ? assembleEntry(candidate, second) : undefined;
        const retryErrors = retryEntry ? validateCandidate(retryEntry, seen) : ['retry returned no classification'];
        if (retryErrors.length === 0 && retryEntry) {
          entry = retryEntry;
          errors = [];
        } else {
          entry = undefined;
          errors = retryErrors;
        }
      } catch (err) {
        entry = undefined;
        errors = [`retry unparsable: ${String(err)}`];
      }
    }

    if (!errors.length && entry) {
      addSeen(entry, seen);
      results.push({ candidate, status: 'accepted', entry });
    } else {
      results.push({ candidate, status: 'quarantined', errors });
    }
  }
  return results;
}

async function callLLMHttp(system: string, user: string): Promise<string> {
  const res = await fetch(`${LLM_URL}/chat/completions`, {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({
      model: LLM_MODEL,
      temperature: 0.2,
      messages: [
        { role: 'system', content: system },
        { role: 'user', content: user },
      ],
    }),
  });
  if (!res.ok) throw new Error(`LLM request failed: ${res.status} ${await res.text()}`);
  const data = (await res.json()) as { choices?: Array<{ message?: { content?: string } }> };
  return data.choices?.[0]?.message?.content ?? '';
}

async function mapWithConcurrency<T, R>(items: T[], limit: number, fn: (item: T) => Promise<R>): Promise<R[]> {
  const results: R[] = new Array(items.length);
  let next = 0;
  const workers = Array.from({ length: Math.min(limit, items.length) }, async () => {
    while (next < items.length) {
      const i = next++;
      results[i] = await fn(items[i]);
    }
  });
  await Promise.all(workers);
  return results;
}

// Resume state: classification-log.jsonl records accepted AND quarantined ids;
// reruns skip both (delete quarantine lines to retry those with a better prompt).
async function main(): Promise<void> {
  const root = join(import.meta.dir, '..');
  const catalogDir = join(root, 'catalog');
  const candidatesPath = join(catalogDir, 'candidates.json');
  if (!existsSync(candidatesPath)) {
    throw new Error('catalog/candidates.json missing — run: bun scripts/ingest-catalog-sources.ts');
  }
  const { candidates } = (await Bun.file(candidatesPath).json()) as { candidates: Candidate[] };

  const logPath = join(catalogDir, 'classification-log.jsonl');
  const done = new Set<string>();
  if (existsSync(logPath)) {
    for (const line of readFileSync(logPath, 'utf8').split('\n')) {
      if (line.trim()) done.add((JSON.parse(line) as { id: string }).id);
    }
  }

  const seen = new Map<string, string>();
  for (const raw of await loadCatalogEntries(catalogDir)) {
    addSeen(raw as Record<string, unknown>, seen);
  }

  const args = process.argv.slice(2);
  const limitIdx = args.indexOf('--limit');
  const limit = limitIdx >= 0 ? Number(args[limitIdx + 1]) : undefined;
  const pending = candidates.filter((c) => !done.has(c.id));
  const batch = limit ? pending.slice(0, limit) : pending;
  console.log(`candidates: ${candidates.length}; already done: ${done.size}; processing: ${batch.length}`);

  const generatedDir = join(catalogDir, 'apps', 'generated');
  mkdirSync(generatedDir, { recursive: true });
  const quarantinePath = join(catalogDir, 'quarantine.jsonl');

  const chunks: Candidate[][] = [];
  for (let i = 0; i < batch.length; i += BATCH_SIZE) chunks.push(batch.slice(i, i + BATCH_SIZE));

  // Classify in parallel against a per-chunk snapshot of the initial seen
  // map, then merge sequentially: a shared `seen` mutated during parallel
  // runs lets two chunks accept the same matcher. The sequential merge
  // re-checks collisions in batch order and quarantines duplicates.
  const chunkResults = await mapWithConcurrency(chunks, LLM_CONCURRENCY, async (chunk) => {
    return classifyBatch(chunk, callLLMHttp, new Map(seen));
  });
  let accepted = 0;
  let quarantined = 0;
  for (const results of chunkResults) {
    for (const result of results) {
      const collision =
        result.status === 'accepted' && result.entry
          ? checkIncrementalCollision(result.entry, seen)
          : null;
      if (collision) {
        result.status = 'quarantined';
        result.entry = undefined;
        result.errors = [collision];
      }
      if (result.status === 'accepted' && result.entry) {
        addSeen(result.entry, seen);
        writeFileSync(join(generatedDir, `${result.candidate.id}.toml`), entryToToml(result.entry));
        appendFileSync(logPath, JSON.stringify({ id: result.candidate.id, status: 'accepted' }) + '\n');
        accepted++;
      } else {
        appendFileSync(
          quarantinePath,
          JSON.stringify({ id: result.candidate.id, name: result.candidate.name, source: result.candidate.source, errors: result.errors }) + '\n',
        );
        appendFileSync(logPath, JSON.stringify({ id: result.candidate.id, status: 'quarantined' }) + '\n');
        quarantined++;
      }
    }
  }
  console.log(`finished: accepted ${accepted}, quarantined ${quarantined}`);
}

if (import.meta.main) {
  main().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
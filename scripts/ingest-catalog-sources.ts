#!/usr/bin/env bun
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { loadCatalogEntries } from './build-catalog';

export type CandidateSource = 'flathub' | 'formula' | 'cask' | 'macports';

export interface Candidate {
  id: string;
  name: string;
  summary: string;
  source: CandidateSource;
  flatpakId?: string;
  binary?: string;
}

export function slugify(input: string): string {
  return input
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '');
}

export function normalizeFlathub(
  repoName: string,
  appstream?: { name?: string; summary?: string },
): Candidate {
  const last = repoName.split('.').pop() ?? repoName;
  return {
    id: slugify(repoName),
    name: appstream?.name || last,
    summary: appstream?.summary ?? '',
    source: 'flathub',
    flatpakId: repoName,
  };
}

function isRecordWithName(value: unknown, key: string): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && typeof value[key] === 'string';
}

export function normalizeFormulae(json: unknown[]): Candidate[] {
  return json.filter((f) => isRecordWithName(f, 'name')).map((f) => {
    const name = f.name as string;
    return {
      id: slugify(name),
      name,
      summary: typeof f.desc === 'string' ? f.desc : '',
      source: 'formula' as const,
      binary: name,
    };
  });
}

export function normalizeCasks(json: unknown[]): Candidate[] {
  return json.filter((c) => isRecordWithName(c, 'token')).map((c) => {
    const token = c.token as string;
    const name = typeof c.name === 'string' ? c.name : token;
    return {
      id: slugify(token),
      name,
      summary: typeof c.desc === 'string' ? c.desc : '',
      source: 'cask' as const,
      binary: token,
    };
  });
}

type MacportsPort = { name?: string; description?: string };

// shortcut: name-based denylist of language modules, versioned toolchains, and
// dev shims; it cannot catch every C library (zlib, openssl, glib2 have no name
// pattern). Upgrade to an app-oriented category allowlist if MacPorts noise grows.
const MACPORTS_NON_APP_RE =
  /^(py\d*-|py-|python\d*-|python-|php\d*-|php-|p5\.?\d*-|p5-|perl\d*-|perl-|rb\d*-|rb-|ruby\d*-|ruby-|hs-|haskell-|ghc-|ocaml-|node\d*-|node-|rust-|cargo-|go-|golang-|cabal-|gem-|R-|clang-|llvm-|lldb-|flang-|lib(?!reoffice))/;
const MACPORTS_NON_APP_SUFFIX_RE = /-(select|devel)$/;

export function normalizeMacports(ports: MacportsPort[]): Candidate[] {
  const kept: Candidate[] = [];
  for (const port of ports) {
    if (!port || typeof port.name !== 'string' || !port.name) continue;
    if (MACPORTS_NON_APP_RE.test(port.name) || MACPORTS_NON_APP_SUFFIX_RE.test(port.name)) continue;
    kept.push({
      id: slugify(port.name),
      name: port.name,
      summary: typeof port.description === 'string' ? port.description : '',
      source: 'macports',
      binary: port.name,
    });
  }
  return kept;
}

const SOURCE_PRIORITY: Record<CandidateSource, number> = { cask: 0, formula: 1, macports: 1, flathub: 2 };

export function dedupeAndFilter(
  candidates: Candidate[],
  curatedMatcherValues: Set<string>,
  curatedIds: Set<string>,
): Candidate[] {
  const kept = new Map<string, Candidate>();
  for (const candidate of candidates) {
    // Curated ids win: a generated slug may equal a curated id even when matchers differ
    // (e.g. curated helix matches "hx", a brew formula named "helix" would collide on id).
    if (curatedIds.has(candidate.id)) continue;
    const key = (candidate.binary ?? candidate.flatpakId ?? '').toLowerCase();
    if (!key || curatedMatcherValues.has(key)) continue;
    const existing = kept.get(key);
    if (!existing || SOURCE_PRIORITY[candidate.source] < SOURCE_PRIORITY[existing.source]) {
      kept.set(key, candidate);
    }
  }
  // Second pass: distinct matchers can slug to the same id; keep one per id.
  const byId = new Map<string, Candidate>();
  for (const candidate of kept.values()) {
    const existing = byId.get(candidate.id);
    if (!existing || SOURCE_PRIORITY[candidate.source] < SOURCE_PRIORITY[existing.source]) {
      byId.set(candidate.id, candidate);
    }
  }
  return [...byId.values()];
}

export function writeCandidates(candidates: Candidate[], path: string): void {
  mkdirSync(join(path, '..'), { recursive: true });
  writeFileSync(
    path,
    JSON.stringify({ generatedAt: new Date().toISOString(), candidates }, null, 2) + '\n',
  );
}

// --- fetch layer (network; exercised by the real run, not unit tests) ---

function ghToken(): string | undefined {
  try {
    const result = Bun.spawnSync(['gh', 'auth', 'token']);
    if (result.exitCode === 0) return result.stdout.toString().trim();
  } catch {
    // fall through to env
  }
  return process.env.GITHUB_TOKEN;
}

async function listFlathubRepos(): Promise<string[]> {
  const token = ghToken();
  const repos: string[] = [];
  for (let page = 1; ; page++) {
    const res = await fetch(`https://api.github.com/orgs/flathub/repos?per_page=100&page=${page}`, {
      headers: token ? { authorization: `Bearer ${token}` } : {},
    });
    if (!res.ok) throw new Error(`GitHub org list failed: ${res.status} ${res.statusText}`);
    const batch = (await res.json()) as Array<{ name: string }>;
    repos.push(...batch.map((r) => r.name));
    if (batch.length < 100) break;
  }
  return repos;
}

async function flathubMetadata(id: string, cacheDir: string): Promise<{ name?: string; summary?: string } | undefined> {
  const cachePath = join(cacheDir, `${slugify(id)}.json`);
  if (existsSync(cachePath)) {
    try {
      return JSON.parse(readFileSync(cachePath, 'utf8')) as { name?: string; summary?: string };
    } catch {
      // stale/corrupt cache: refetch below
    }
  }
  const res = await fetch(`https://flathub.org/api/v2/appstream/${id}`);
  if (!res.ok) return undefined;
  const data = (await res.json()) as { name?: string; summary?: string };
  mkdirSync(cacheDir, { recursive: true });
  writeFileSync(cachePath, JSON.stringify({ name: data.name, summary: data.summary }));
  return { name: data.name, summary: data.summary };
}

async function brewJson(url: string): Promise<unknown[]> {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`${url} failed: ${res.status} ${res.statusText}`);
  return (await res.json()) as unknown[];
}

async function fetchMacports(): Promise<MacportsPort[]> {
  const results: MacportsPort[] = [];
  let url: string | null = 'https://ports.macports.org/api/v1/ports/';
  while (url) {
    const res = await fetch(url, { headers: { accept: 'application/json' } });
    if (!res.ok) throw new Error(`macports ports failed: ${res.status} ${res.statusText}`);
    const data = (await res.json()) as { next?: string | null; results?: MacportsPort[] };
    results.push(...(data.results ?? []));
    url = data.next ?? null;
  }
  return results;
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

function curatedMatcherValues(entries: unknown[]): Set<string> {
  const values = new Set<string>();
  for (const entry of entries) {
    const match = (entry as { match?: Record<string, string[]> }).match ?? {};
    for (const list of Object.values(match)) {
      for (const value of list) values.add(value.toLowerCase());
    }
  }
  return values;
}

async function main(): Promise<void> {
  const args = process.argv.slice(2);
  const sampleIdx = args.indexOf('--sample');
  const sample = sampleIdx >= 0 ? Number(args[sampleIdx + 1]) : undefined;

  const root = join(import.meta.dir, '..');
  const catalogDir = join(root, 'catalog');
  const cacheDir = join(catalogDir, 'cache');

  const repos = await listFlathubRepos();
  console.log(`flathub repos: ${repos.length}`);
  const ids = sample ? repos.slice(0, sample) : repos;
  const flathubCandidates = await mapWithConcurrency(ids, 4, (id) => flathubMetadata(id, cacheDir).then((meta) => normalizeFlathub(id, meta)));

  const [formulaJson, caskJson] = await Promise.all([
    brewJson('https://formulae.brew.sh/api/formula.json'),
    brewJson('https://formulae.brew.sh/api/cask.json'),
  ]);
  let formulae = normalizeFormulae(formulaJson);
  let casks = normalizeCasks(caskJson);
  let macports = normalizeMacports(await fetchMacports());
  if (sample) {
    formulae = formulae.slice(0, sample);
    casks = casks.slice(0, sample);
    macports = macports.slice(0, sample);
  }

  const curatedEntries = await loadCatalogEntries(catalogDir);
  const curated = curatedMatcherValues(curatedEntries);
  const curatedIds = new Set(curatedEntries.map((e) => (e as { id: string }).id));
  const candidates = dedupeAndFilter([...flathubCandidates, ...casks, ...formulae, ...macports], curated, curatedIds);
  console.log(`curated matchers: ${curated.size}; candidates after dedupe: ${candidates.length}`);
  writeCandidates(candidates, join(catalogDir, 'candidates.json'));
  console.log('wrote catalog/candidates.json');
}

if (import.meta.main) {
  main().catch((err) => {
    console.error(err);
    process.exit(1);
  });
}
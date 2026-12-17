import type { DiscoveredApp } from '$lib/types/discovery';
import type { CatalogLookupQuery, ResolvedCatalogApp } from '$lib/types/catalog';
import type { PresetDefinition } from '$lib/types/profile';

export function commandBasename(cmd: string): string {
  const clean = cmd.trim().replace(/\/+$/, '');
  const idx = clean.lastIndexOf('/');
  return idx >= 0 ? clean.slice(idx + 1) : clean;
}

export function buildCatalogLookupQuery(app: DiscoveredApp): CatalogLookupQuery {
  const id = app.id.trim();
  const binary = commandBasename(app.command);
  return {
    desktopId: id || undefined,
    // Linux flatpak desktop files are named <flatpak-id>.desktop and macOS discovery
    // reports the CFBundleIdentifier as id; sending the id under all three kinds lets
    // the Rust precedence order resolve any platform.
    flatpakId: id || undefined,
    bundleId: id || undefined,
    binary: binary || undefined,
  };
}

export function presetSummaryFor(preset: PresetDefinition, catalog: ResolvedCatalogApp | null): string {
  return catalog?.presets?.[preset.id]?.summary ?? preset.summary;
}
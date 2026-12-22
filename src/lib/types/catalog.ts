import type { AppCategory, AppType, CapabilitiesConfig } from './profile';

export interface CatalogLookupQuery {
  desktopId?: string;
  flatpakId?: string;
  bundleId?: string;
  binary?: string;
}

export interface CatalogDefaults {
  chromiumProxyHint?: boolean | null;
  workingDir?: string | null;
  extraAllowWrite: string[];
  extraAllowedDomains: string[];
  ownDataDirs: string[];
  note?: string | null;
  extraCapabilities?: CapabilitiesConfig | null;
}

export interface ResolvedCatalogApp {
  id: string;
  name: string;
  category: AppCategory;
  appType: AppType;
  tier: string;
  defaults: CatalogDefaults;
  presets: Record<string, { summary: string }>;
}
import { invoke } from '@tauri-apps/api/core';
import type { CatalogLookupQuery, ResolvedCatalogApp } from '$lib/types/catalog';

export const catalogApi = {
  lookup: (query: CatalogLookupQuery): Promise<ResolvedCatalogApp | null> =>
    invoke('lookup_catalog_app', { query }),
};
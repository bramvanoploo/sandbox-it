import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import type { DiscoveredApp } from '$lib/types/discovery';

export const discoveryApi = {
  listInstalledApps: (): Promise<DiscoveredApp[]> => invoke('discover_installed_apps'),
  autocompleteCommand: (input: string): Promise<string[]> =>
    invoke('autocomplete_command', { input }),
  pickExecutableFile: async (): Promise<string | null> => {
    const selected = await open({
      multiple: false,
      directory: false,
      title: 'Select executable or script',
    });
    return typeof selected === 'string' ? selected : null;
  },
  pickFolder: async (title = 'Select folder'): Promise<string | null> => {
    const selected = await open({
      multiple: false,
      directory: true,
      title,
    });
    return typeof selected === 'string' ? selected : null;
  },
};

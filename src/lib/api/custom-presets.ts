import { invoke } from '@tauri-apps/api/core';
import type { CustomPreset, SaveCustomPresetInput } from '$lib/types/profile';

export const customPresetsApi = {
  list: (): Promise<CustomPreset[]> => invoke('list_custom_presets'),
  save: (input: SaveCustomPresetInput): Promise<CustomPreset> =>
    invoke('save_custom_preset', { input }),
  promote: (id: string): Promise<CustomPreset> => invoke('promote_custom_preset', { id }),
  demote: (id: string, appId: string): Promise<CustomPreset> =>
    invoke('demote_custom_preset', { id, appId }),
  remove: (id: string): Promise<void> => invoke('delete_custom_preset', { id }),
};
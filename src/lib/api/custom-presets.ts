import { invoke } from '@tauri-apps/api/core';
import type { AppCategory, CustomPreset, SaveCustomPresetInput } from '$lib/types/profile';

export const customPresetsApi = {
  list: (): Promise<CustomPreset[]> => invoke('list_custom_presets'),
  save: (input: SaveCustomPresetInput): Promise<CustomPreset> =>
    invoke('save_custom_preset', { input }),
  promote: (id: string): Promise<CustomPreset> => invoke('promote_custom_preset', { id }),
  demote: (id: string, categoryId: AppCategory): Promise<CustomPreset> =>
    invoke('demote_custom_preset', { id, categoryId }),
  remove: (id: string): Promise<void> => invoke('delete_custom_preset', { id }),
};
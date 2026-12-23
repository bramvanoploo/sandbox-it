import { invoke } from '@tauri-apps/api/core';
import type { PostUpdateState, UpdateState } from '$lib/updates.svelte';

export function getUpdateState(): Promise<UpdateState> {
  return invoke('get_update_state');
}

export function startUpdate(): Promise<void> {
  return invoke('start_update');
}

export function dismissUpdate(): Promise<void> {
  return invoke('dismiss_update');
}

export function getPostUpdateState(): Promise<PostUpdateState> {
  return invoke('get_post_update_state');
}

export function markNotesSeen(): Promise<void> {
  return invoke('mark_notes_seen');
}

export function demoUpdate(kind: 'available' | 'error' | null): Promise<UpdateState> {
  return invoke('demo_update', { kind });
}
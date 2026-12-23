import { listen } from '@tauri-apps/api/event';
import {
  dismissUpdate,
  getPostUpdateState,
  getUpdateState,
  markNotesSeen,
  startUpdate,
} from '$lib/api/updates';

export type UpdateStatus = 'idle' | 'checking' | 'available' | 'downloading' | 'error';

export interface UpdateState {
  status: UpdateStatus;
  current: string;
  latest: string | null;
  selfUpdate: boolean;
  htmlUrl: string | null;
  error: string | null;
  dismissed: boolean;
}

export interface PostUpdateState {
  needsOverlay: boolean;
  version: string;
  notes: string;
  htmlUrl: string;
}

const IDLE_STATE: UpdateState = {
  status: 'idle',
  current: '',
  latest: null,
  selfUpdate: false,
  htmlUrl: null,
  error: null,
  dismissed: false,
};

class UpdatesStore {
  state = $state<UpdateState>({ ...IDLE_STATE });
  postUpdate = $state<PostUpdateState | null>(null);

  /** Subscribes first, then loads the current state; returns the unlisten fn. */
  async init(): Promise<() => void> {
    const unlisten = await listen<UpdateState>('sandbox-it://update-state', (event) => {
      this.state = event.payload;
    }).catch(() => () => {});
    try {
      this.state = await getUpdateState();
      this.postUpdate = await getPostUpdateState();
    } catch {
      // Keep idle defaults outside Tauri or when loading fails.
    }
    return unlisten;
  }

  async startUpdate(): Promise<void> {
    try {
      await startUpdate();
    } catch (err) {
      this.state = { ...this.state, error: String(err) };
    }
  }

  async dismiss(): Promise<void> {
    try {
      await dismissUpdate();
    } catch (err) {
      this.state = { ...this.state, error: String(err) };
    }
  }

  /** Closes the release-notes overlay and pins the version so it shows once. */
  async markNotesSeen(): Promise<void> {
    this.postUpdate = null;
    try {
      await markNotesSeen();
    } catch (err) {
      console.warn('Failed to mark release notes seen', err);
    }
  }
}

export const updatesStore = new UpdatesStore();
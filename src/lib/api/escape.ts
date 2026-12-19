import { invoke } from '@tauri-apps/api/core';

export interface EscapeHit {
  port: number;
  pid: number;
  command: string;
  serviceManaged: boolean;
}

export interface SandboxProcess {
  pid: number;
  command: string;
}

export const escapeApi = {
  detect: (profileId: string): Promise<EscapeHit[]> =>
    invoke('detect_backend_escape', { profileId }),
  processes: (profileId: string): Promise<SandboxProcess[]> =>
    invoke('list_sandbox_processes', { profileId }),
  contain: (profileId: string): Promise<string> => invoke('contain_backend', { profileId }),
};
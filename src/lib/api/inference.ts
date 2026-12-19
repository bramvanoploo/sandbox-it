import { invoke } from '@tauri-apps/api/core';

export interface ProbeResult {
  reachable: boolean;
  detail?: string | null;
}

export interface ScanHit {
  port: number;
  reachable: boolean;
  detail?: string | null;
}

export const inferenceApi = {
  probe: (host: string, port: number): Promise<ProbeResult> =>
    invoke('inference_probe_server', { host, port }),
  scan: (host: string, ports: number[]): Promise<ScanHit[]> =>
    invoke('inference_scan_ports', { host, ports }),
  installed: (serverId: string): Promise<boolean> =>
    invoke('inference_is_server_installed', { serverId }),
};
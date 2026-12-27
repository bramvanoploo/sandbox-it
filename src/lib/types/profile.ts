export type AppType = 'gui' | 'tui' | 'cli';

export type AppCategory =
  | 'ai-agent'
  | 'web-browser'
  | 'audio-production'
  | 'video-creative'
  | 'productivity-chat'
  | 'system-utility'
  | 'desktop-utility'
  | 'cli-tool'
  | 'background-service';

export type ProtectionLevel = 'strict' | 'balanced' | 'open';

export interface CommandParameter {
  flag: string;
  value?: string | null;
}

export interface AppTarget {
  command: string;
  parameters: CommandParameter[];
  args: string[];
  workingDir?: string | null;
  chromiumProxyHint: boolean;
}

export interface LauncherState {
  installed: boolean;
  path?: string | null;
}

export interface PromptsConfig {
  enabled: boolean;
  network: boolean;
  filesystem: boolean;
  mutedNetwork: string[];
  mutedFilesystem: string[];
  alwaysAllowedNetwork: string[];
  alwaysAllowedFilesystem: string[];
}

export interface CapabilitiesConfig {
  display: boolean;
  gpu: boolean;
  audioPlayback: boolean;
  audioCapture: boolean;
  videoCapture: boolean;
  desktopPortals: boolean;
  clipboard: boolean;
  pty: boolean;
}

export interface NetworkConfig {
  disabled?: boolean;
  allowedDomains: string[];
  deniedDomains: string[];
  allowedPorts?: number[];
  deniedPorts?: number[];
  allowLocalBinding?: boolean;
  allowAllUnixSockets?: boolean;
  allowUnixSockets?: string[];
  allowUnauthenticatedHttpProxy?: boolean;
  allowMachLookup?: string[];
}

/** Runtime path entry: plain string, or `{ path, literal: true }` (no glob expansion, no symlink resolution). */
export type FilesystemPathEntry = string | { path: string; literal: true };

export interface FilesystemConfig {
  disabled?: boolean;
  denyRead: FilesystemPathEntry[];
  allowRead?: FilesystemPathEntry[];
  allowWrite: FilesystemPathEntry[];
  denyWrite: FilesystemPathEntry[];
  allowGitConfig?: boolean;
  allowDevices?: string[];
}

export interface SeccompConfig {
  applyPath?: string;
}

export interface TelemetryConfig {
  /** Emit file-block events to the Activity log. Default true; false opts out. */
  filesystem?: boolean;
}

export type CredentialMode = 'deny' | 'mask';

export interface CredentialFileConfig {
  path: string;
  mode: CredentialMode;
}

export interface CredentialEnvVarConfig {
  name: string;
  mode: CredentialMode;
}

export interface CredentialsConfig {
  files?: CredentialFileConfig[];
  envVars?: CredentialEnvVarConfig[];
  allowPlaintextInject?: boolean;
}

export interface SandboxRuntimeConfig {
  capabilities?: CapabilitiesConfig;
  network: NetworkConfig;
  filesystem: FilesystemConfig;
  credentials?: CredentialsConfig;
  seccomp?: SeccompConfig;
  telemetry?: TelemetryConfig;
  allowBrowserProcess?: boolean;
  allowAppleEvents?: boolean;
  allowProcessSignals?: boolean;
  enableWeakerNetworkIsolation?: boolean;
}

export interface InferenceServerEntry {
  serverId: string;
  host: string;
  port: number;
}

export interface BackendDecl {
  name: string;
  command: string[];
}

export interface AppProfile {
  schemaVersion: number;
  id: string;
  name: string;
  appType: AppType;
  category: AppCategory;
  presetId: string;
  customized: boolean;
  /** Custom preset this profile is based on; baseline for diff/reset. UI marker; config lives in sandbox. */
  customPresetId?: string | null;
  /** Expert UI mode: reveals technical controls. UI-only, never part of the sandbox config. */
  expertMode?: boolean;
  /** Inference server picker state. UI-only marker; enforcement rules live in allowedDomains. */
  inferenceServers?: InferenceServerEntry[];
  /** Backends launched inside this app's sandbox at launch time. */
  backends?: BackendDecl[];
  /** App's own data/config dirs (identity): kept writable and protected from deny rules. */
  ownDataDirs?: string[];
  /** Absolute (home-expanded) copies of ownDataDirs, resolved by the backend at creation. */
  ownDataDirsResolved?: string[];
  /** Skip the per-profile XDG app-data redirect: app uses its host config dir as-is. */
  useHostAppData?: boolean;
  icon?: string | null;
  appId?: string | null;
  target: AppTarget;
  launcher: LauncherState;
  prompts: PromptsConfig;
  sandbox: SandboxRuntimeConfig;
}

export interface PresetDefinition {
  id: string;
  label: string;
  summary: string;
  protectionLevel: ProtectionLevel;
  recommended: boolean;
}

export interface CategoryDefinition {
  id: AppCategory;
  label: string;
  description: string;
  defaultAppType: AppType;
  folderPromptLabel: string;
  defaultFolders: string[];
  presets: PresetDefinition[];
}

export interface CreateProfileInput {
  id?: string | null;
  name: string;
  appType: AppType;
  category: AppCategory;
  presetId: string;
  icon?: string | null;
  appId?: string | null;
  command: string;
  parameters: CommandParameter[];
  workingDir?: string | null;
  chromiumProxyHint?: boolean;
  extraAllowWrite?: string[];
  extraAllowedDomains?: string[];
  extraCapabilities?: Partial<CapabilitiesConfig>;
  /** App's own data/config dirs; seeded into allowWrite. Backend also appends
   * existence-checked dirs derived from name/binary/flatpak id. */
  ownDataDirs?: string[];
  /** Skip the per-profile XDG app-data redirect (app keeps its host data dirs). */
  useHostAppData?: boolean;
  inferenceServers?: InferenceServerEntry[];
  customPresetId?: string | null;
}

export type CustomPresetScope = 'category' | 'global';

export interface CustomPreset {
  id: string;
  name: string;
  scope: CustomPresetScope;
  categoryId?: AppCategory | null;
  config: SandboxRuntimeConfig;
}

export interface SaveCustomPresetInput {
  /** Set to update an existing preset in place instead of creating a new one. */
  id?: string | null;
  name: string;
  scope: CustomPresetScope;
  categoryId?: AppCategory | null;
  config: SandboxRuntimeConfig;
}

/// <reference types="vite/client" />

declare module 'virtual:release-info' {
  import type { ReleaseInfo } from '../scripts/release-info';
  export const releaseInfo: ReleaseInfo;
}

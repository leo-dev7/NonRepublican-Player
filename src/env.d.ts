/// <reference types="vite/client" />
/// <reference types="@sveltejs/vite-plugin-svelte" />

import type { ElectronAPI } from './api/tauri-bridge'

declare global {
  interface Window {
    api: ElectronAPI
  }
}

export {}

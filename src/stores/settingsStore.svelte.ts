import type { AppSettings } from '@shared/types/settings'
import { DEFAULT_SETTINGS } from '@shared/types/settings'

export class SettingsStore {
  settings = $state<AppSettings>({ ...DEFAULT_SETTINGS })
  loaded = $state(false)

  async load() {
    try {
      const res = await window.api.getSettings()
      if (res) {
        this.settings = { ...DEFAULT_SETTINGS, ...res }
      }
    } catch {
      this.settings = { ...DEFAULT_SETTINGS }
    } finally {
      this.loaded = true
    }
  }

  async update(partial: Partial<AppSettings>) {
    await window.api.setSettings(partial)
    this.settings = { ...this.settings, ...partial }
  }
}

export const settingsStore = new SettingsStore()

export function useSettingsStore() {
  return settingsStore
}


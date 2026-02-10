// ─── Settings Store ────────────────────────────────────────────
// Persisted app settings using MMKV

import { create } from 'zustand';
import { MMKV } from 'react-native-mmkv';
import type { AppSettings } from '@/types';
import { DEFAULT_SETTINGS } from '@/types';

const storage = new MMKV({ id: 'swiftdrop-settings' });

function loadSettings(): AppSettings {
  const raw = storage.getString('settings');
  if (!raw) return DEFAULT_SETTINGS;
  try {
    return { ...DEFAULT_SETTINGS, ...JSON.parse(raw) };
  } catch {
    return DEFAULT_SETTINGS;
  }
}

function saveSettings(settings: AppSettings): void {
  storage.set('settings', JSON.stringify(settings));
}

interface SettingsState extends AppSettings {
  /** Update one or more settings */
  update: (partial: Partial<AppSettings>) => void;
  /** Reset all settings to defaults */
  reset: () => void;
}

export const useSettingsStore = create<SettingsState>((set, get) => ({
  ...loadSettings(),

  update: (partial) => {
    const next = { ...get(), ...partial };
    // Strip out non-serializable / action keys before saving
    const { update: _, reset: __, ...serializable } = next;
    saveSettings(serializable as AppSettings);
    set(partial);
  },

  reset: () => {
    saveSettings(DEFAULT_SETTINGS);
    set(DEFAULT_SETTINGS);
  },
}));

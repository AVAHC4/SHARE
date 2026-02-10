// ─── Auth Store ────────────────────────────────────────────────
// Manages authentication state with SecureStore persistence

import { create } from 'zustand';
import { authApi } from '@/api/auth';
import type { AuthTokens, UserProfile } from '@/types';

interface AuthState {
  // State
  tokens: AuthTokens | null;
  profile: UserProfile | null;
  isAuthenticated: boolean;
  isLoading: boolean;
  error: string | null;

  // Actions
  initialize: () => Promise<void>;
  register: (deviceName: string, deviceId: string) => Promise<boolean>;
  login: (deviceId: string, secret: string) => Promise<boolean>;
  logout: () => Promise<void>;
  refreshProfile: () => Promise<void>;
  clearError: () => void;
}

export const useAuthStore = create<AuthState>((set, get) => ({
  tokens: null,
  profile: null,
  isAuthenticated: false,
  isLoading: true, // Start loading until initialize completes
  error: null,

  initialize: async () => {
    try {
      set({ isLoading: true, error: null });
      const tokens = await authApi.restoreSession();
      if (tokens) {
        const profile = await authApi.getProfile().catch(() => null);
        set({
          tokens,
          profile,
          isAuthenticated: true,
          isLoading: false,
        });
      } else {
        set({ isLoading: false });
      }
    } catch {
      set({ isLoading: false, isAuthenticated: false });
    }
  },

  register: async (deviceName, deviceId) => {
    try {
      set({ isLoading: true, error: null });
      const tokens = await authApi.register(deviceName, deviceId);
      const profile = await authApi.getProfile().catch(() => null);
      set({
        tokens,
        profile,
        isAuthenticated: true,
        isLoading: false,
      });
      return true;
    } catch (err) {
      set({
        isLoading: false,
        error: err instanceof Error ? err.message : 'Registration failed',
      });
      return false;
    }
  },

  login: async (deviceId, secret) => {
    try {
      set({ isLoading: true, error: null });
      const tokens = await authApi.login(deviceId, secret);
      const profile = await authApi.getProfile().catch(() => null);
      set({
        tokens,
        profile,
        isAuthenticated: true,
        isLoading: false,
      });
      return true;
    } catch (err) {
      set({
        isLoading: false,
        error: err instanceof Error ? err.message : 'Login failed',
      });
      return false;
    }
  },

  logout: async () => {
    await authApi.logout();
    set({
      tokens: null,
      profile: null,
      isAuthenticated: false,
      error: null,
    });
  },

  refreshProfile: async () => {
    if (!get().isAuthenticated) return;
    try {
      const profile = await authApi.getProfile();
      set({ profile });
    } catch {
      // Silently fail — profile is non-critical
    }
  },

  clearError: () => set({ error: null }),
}));

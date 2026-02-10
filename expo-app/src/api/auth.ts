// ─── Auth API ──────────────────────────────────────────────────

import * as SecureStore from 'expo-secure-store';
import { api, setTokenHandlers } from './client';
import type { AuthTokens, UserProfile } from '@/types';

const TOKEN_KEY = 'swiftdrop_auth_tokens';

// ─── Secure Token Storage ──────────────────────────────────────

async function saveTokens(tokens: AuthTokens): Promise<void> {
  await SecureStore.setItemAsync(TOKEN_KEY, JSON.stringify(tokens));
}

async function loadTokens(): Promise<AuthTokens | null> {
  const raw = await SecureStore.getItemAsync(TOKEN_KEY);
  if (!raw) return null;
  try {
    return JSON.parse(raw) as AuthTokens;
  } catch {
    return null;
  }
}

async function clearTokens(): Promise<void> {
  await SecureStore.deleteItemAsync(TOKEN_KEY);
}

// ─── Token state (module-level) ────────────────────────────────

let _tokens: AuthTokens | null = null;

function isTokenExpired(tokens: AuthTokens): boolean {
  // 30-second buffer before actual expiry
  return Date.now() >= tokens.expiresAt - 30_000;
}

// ─── Wire up to API client ────────────────────────────────────

setTokenHandlers(
  // getToken
  async () => {
    if (!_tokens) {
      _tokens = await loadTokens();
    }
    if (_tokens && isTokenExpired(_tokens)) {
      const refreshed = await authApi.refreshSession();
      return refreshed ? _tokens.accessToken : null;
    }
    return _tokens?.accessToken ?? null;
  },
  // refreshToken
  async () => authApi.refreshSession(),
);

// ─── Auth API endpoints ────────────────────────────────────────

export const authApi = {
  /** Register a new device and get initial tokens */
  async register(deviceName: string, deviceId: string): Promise<AuthTokens> {
    const tokens = await api.post<AuthTokens>(
      '/api/v1/auth/register',
      { deviceName, deviceId },
      { auth: false, retry: false },
    );
    _tokens = tokens;
    await saveTokens(tokens);
    return tokens;
  },

  /** Authenticate with an existing device identity */
  async login(deviceId: string, secret: string): Promise<AuthTokens> {
    const tokens = await api.post<AuthTokens>(
      '/api/v1/auth/login',
      { deviceId, secret },
      { auth: false, retry: false },
    );
    _tokens = tokens;
    await saveTokens(tokens);
    return tokens;
  },

  /** Refresh access token using the refresh token */
  async refreshSession(): Promise<boolean> {
    if (!_tokens?.refreshToken) return false;

    try {
      const newTokens = await api.post<AuthTokens>(
        '/api/v1/auth/refresh',
        { refreshToken: _tokens.refreshToken },
        { auth: false, retry: false },
      );
      _tokens = newTokens;
      await saveTokens(newTokens);
      return true;
    } catch {
      // Refresh failed — force re-login
      _tokens = null;
      await clearTokens();
      return false;
    }
  },

  /** Get the current user's profile */
  async getProfile(): Promise<UserProfile> {
    return api.get<UserProfile>('/api/v1/auth/me');
  },

  /** Sign out: clear tokens locally and invalidate on server */
  async logout(): Promise<void> {
    try {
      await api.post('/api/v1/auth/logout', {}, { retry: false });
    } catch {
      // Best-effort server logout
    }
    _tokens = null;
    await clearTokens();
  },

  /** Check if we have stored tokens */
  async hasStoredSession(): Promise<boolean> {
    const tokens = await loadTokens();
    return tokens !== null;
  },

  /** Restore session from secure storage */
  async restoreSession(): Promise<AuthTokens | null> {
    _tokens = await loadTokens();
    return _tokens;
  },
};

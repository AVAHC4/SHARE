// ─── API Client ────────────────────────────────────────────────
// Central HTTP client with interceptors, retry, and token refresh

import Constants from 'expo-constants';
import { withRetry, CancelToken } from '@/utils/retry';
import type { ApiError, PaginatedResponse } from '@/types';

const API_BASE =
  Constants.expoConfig?.extra?.API_BASE_URL ??
  process.env.EXPO_PUBLIC_API_BASE_URL ??
  'http://localhost:8080';

// ─── Token management (injected by auth store) ────────────────

type TokenGetter = () => Promise<string | null>;
type TokenRefresher = () => Promise<boolean>;

let _getToken: TokenGetter = async () => null;
let _refreshToken: TokenRefresher = async () => false;

export function setTokenHandlers(get: TokenGetter, refresh: TokenRefresher) {
  _getToken = get;
  _refreshToken = refresh;
}

// ─── HTTP Error ────────────────────────────────────────────────

export class HttpError extends Error {
  constructor(
    public readonly status: number,
    public readonly body: ApiError,
    public readonly url: string,
  ) {
    super(`[${status}] ${body.message}`);
    this.name = 'HttpError';
  }

  get isUnauthorized() {
    return this.status === 401;
  }
  get isNotFound() {
    return this.status === 404;
  }
  get isRateLimited() {
    return this.status === 429;
  }
  get isServerError() {
    return this.status >= 500;
  }
}

// ─── Request helpers ───────────────────────────────────────────

interface RequestOptions {
  headers?: Record<string, string>;
  signal?: AbortSignal;
  retry?: boolean;
  auth?: boolean;
}

async function buildHeaders(options: RequestOptions): Promise<Headers> {
  const headers = new Headers({
    'Content-Type': 'application/json',
    Accept: 'application/json',
    ...options.headers,
  });

  if (options.auth !== false) {
    const token = await _getToken();
    if (token) {
      headers.set('Authorization', `Bearer ${token}`);
    }
  }

  return headers;
}

async function handleResponse<T>(response: Response, url: string): Promise<T> {
  if (response.ok) {
    if (response.status === 204) return undefined as T;
    return response.json();
  }

  let body: ApiError;
  try {
    body = await response.json();
  } catch {
    body = { code: 'UNKNOWN', message: response.statusText };
  }

  throw new HttpError(response.status, body, url);
}

/** Automatically refresh token on 401 and retry once */
async function fetchWithTokenRefresh<T>(
  url: string,
  init: RequestInit,
  options: RequestOptions,
): Promise<T> {
  try {
    const response = await fetch(url, init);
    return await handleResponse<T>(response, url);
  } catch (error) {
    if (error instanceof HttpError && error.isUnauthorized && options.auth !== false) {
      const refreshed = await _refreshToken();
      if (refreshed) {
        // Retry with new token
        const newHeaders = await buildHeaders(options);
        const retryResponse = await fetch(url, { ...init, headers: newHeaders });
        return handleResponse<T>(retryResponse, url);
      }
    }
    throw error;
  }
}

// ─── Public API methods ────────────────────────────────────────

async function request<T>(
  method: string,
  path: string,
  body?: unknown,
  options: RequestOptions = {},
): Promise<T> {
  const url = `${API_BASE}${path}`;
  const headers = await buildHeaders(options);

  const init: RequestInit = {
    method,
    headers,
    signal: options.signal,
    ...(body != null ? { body: JSON.stringify(body) } : {}),
  };

  const doRequest = () => fetchWithTokenRefresh<T>(url, init, options);

  if (options.retry !== false) {
    return withRetry(doRequest, {
      maxAttempts: 3,
      onRetry: (attempt, error, delayMs) => {
        console.warn(`[API] Retry ${attempt} for ${method} ${path} after ${delayMs}ms`, error);
      },
    });
  }

  return doRequest();
}

export const api = {
  get: <T>(path: string, opts?: RequestOptions) => request<T>('GET', path, undefined, opts),

  post: <T>(path: string, body?: unknown, opts?: RequestOptions) =>
    request<T>('POST', path, body, opts),

  put: <T>(path: string, body?: unknown, opts?: RequestOptions) =>
    request<T>('PUT', path, body, opts),

  patch: <T>(path: string, body?: unknown, opts?: RequestOptions) =>
    request<T>('PATCH', path, body, opts),

  delete: <T>(path: string, opts?: RequestOptions) => request<T>('DELETE', path, undefined, opts),

  /** Fetch a paginated list */
  paginated: <T>(path: string, page: number, pageSize = 20, opts?: RequestOptions) =>
    request<PaginatedResponse<T>>(
      'GET',
      `${path}?page=${page}&pageSize=${pageSize}`,
      undefined,
      opts,
    ),
};

export { CancelToken };

// ─── Retry Utility ─────────────────────────────────────────────
// Exponential backoff with jitter for API calls

export interface RetryConfig {
  /** Max number of attempts (including the first) */
  maxAttempts: number;
  /** Base delay in ms */
  baseDelay: number;
  /** Maximum delay cap in ms */
  maxDelay: number;
  /** Jitter factor (0–1) added to prevent thundering herd */
  jitterFactor: number;
  /** HTTP status codes that should trigger a retry */
  retryableStatuses: number[];
  /** Called before each retry; return false to abort */
  onRetry?: (attempt: number, error: unknown, delayMs: number) => boolean | void;
}

const DEFAULT_RETRY: RetryConfig = {
  maxAttempts: 3,
  baseDelay: 500,
  maxDelay: 10_000,
  jitterFactor: 0.25,
  retryableStatuses: [408, 429, 500, 502, 503, 504],
};

function delay(ms: number): Promise<void> {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function computeDelay(attempt: number, config: RetryConfig): number {
  const exp = Math.min(config.baseDelay * Math.pow(2, attempt), config.maxDelay);
  const jitter = exp * config.jitterFactor * Math.random();
  return exp + jitter;
}

function isRetryableError(error: unknown, config: RetryConfig): boolean {
  if (error instanceof TypeError) return true; // network failure
  if (error && typeof error === 'object' && 'status' in error) {
    return config.retryableStatuses.includes((error as { status: number }).status);
  }
  return false;
}

/**
 * Execute an async function with exponential backoff retry.
 *
 * ```ts
 * const data = await withRetry(() => api.getDevices(), { maxAttempts: 3 });
 * ```
 */
export async function withRetry<T>(
  fn: () => Promise<T>,
  options: Partial<RetryConfig> = {},
): Promise<T> {
  const config = { ...DEFAULT_RETRY, ...options };
  let lastError: unknown;

  for (let attempt = 0; attempt < config.maxAttempts; attempt++) {
    try {
      return await fn();
    } catch (error) {
      lastError = error;

      const isLast = attempt === config.maxAttempts - 1;
      if (isLast || !isRetryableError(error, config)) {
        throw error;
      }

      const ms = computeDelay(attempt, config);
      const shouldContinue = config.onRetry?.(attempt + 1, error, ms);
      if (shouldContinue === false) throw error;

      await delay(ms);
    }
  }

  throw lastError;
}

/** Cancel token for aborting in-flight requests */
export class CancelToken {
  private controller = new AbortController();

  get signal(): AbortSignal {
    return this.controller.signal;
  }

  get isCancelled(): boolean {
    return this.controller.signal.aborted;
  }

  cancel(reason?: string): void {
    this.controller.abort(reason);
  }
}

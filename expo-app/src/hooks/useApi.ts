// ─── useApi Hook ───────────────────────────────────────────────
// Generic hook for API calls with loading, error, and retry state

import { useState, useCallback, useRef, useEffect } from 'react';

interface UseApiOptions {
  /** Call API immediately on mount */
  immediate?: boolean;
}

interface UseApiReturn<T> {
  data: T | null;
  isLoading: boolean;
  error: string | null;
  execute: (...args: unknown[]) => Promise<T | null>;
  reset: () => void;
  retry: () => Promise<T | null>;
}

export function useApi<T>(
  apiFn: (...args: unknown[]) => Promise<T>,
  options: UseApiOptions = {},
): UseApiReturn<T> {
  const [data, setData] = useState<T | null>(null);
  const [isLoading, setIsLoading] = useState(options.immediate ?? false);
  const [error, setError] = useState<string | null>(null);
  const lastArgs = useRef<unknown[]>([]);
  const isMounted = useRef(true);

  useEffect(() => {
    isMounted.current = true;
    return () => {
      isMounted.current = false;
    };
  }, []);

  const execute = useCallback(
    async (...args: unknown[]): Promise<T | null> => {
      lastArgs.current = args;
      setIsLoading(true);
      setError(null);

      try {
        const result = await apiFn(...args);
        if (isMounted.current) {
          setData(result);
          setIsLoading(false);
        }
        return result;
      } catch (err) {
        if (isMounted.current) {
          const message = err instanceof Error ? err.message : 'An error occurred';
          setError(message);
          setIsLoading(false);
        }
        return null;
      }
    },
    [apiFn],
  );

  const retry = useCallback(() => {
    return execute(...lastArgs.current);
  }, [execute]);

  const reset = useCallback(() => {
    setData(null);
    setError(null);
    setIsLoading(false);
  }, []);

  // Call on mount if immediate
  useEffect(() => {
    if (options.immediate) {
      execute();
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return { data, isLoading, error, execute, reset, retry };
}

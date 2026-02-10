// ─── usePaginatedList Hook ─────────────────────────────────────
// Manages paginated list fetching with append-on-scroll

import { useState, useCallback, useRef, useEffect } from 'react';
import type { PaginatedResponse } from '@/types';

interface UsePaginatedListReturn<T> {
  data: T[];
  isLoading: boolean;
  isRefreshing: boolean;
  isLoadingMore: boolean;
  error: string | null;
  hasMore: boolean;
  page: number;
  refresh: () => Promise<void>;
  loadMore: () => Promise<void>;
  retry: () => Promise<void>;
}

export function usePaginatedList<T>(
  fetcher: (page: number, pageSize: number) => Promise<PaginatedResponse<T>>,
  pageSize = 20,
  autoLoad = true,
): UsePaginatedListReturn<T> {
  const [data, setData] = useState<T[]>([]);
  const [isLoading, setIsLoading] = useState(autoLoad);
  const [isRefreshing, setIsRefreshing] = useState(false);
  const [isLoadingMore, setIsLoadingMore] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [page, setPage] = useState(1);
  const [hasMore, setHasMore] = useState(true);
  const isMounted = useRef(true);

  useEffect(() => {
    isMounted.current = true;
    return () => {
      isMounted.current = false;
    };
  }, []);

  const fetchPage = useCallback(
    async (pageNum: number, append: boolean) => {
      try {
        const result = await fetcher(pageNum, pageSize);
        if (!isMounted.current) return;

        setData((prev) => (append ? [...prev, ...result.data] : result.data));
        setHasMore(result.hasNextPage);
        setPage(pageNum + 1);
        setError(null);
      } catch (err) {
        if (isMounted.current) {
          setError(err instanceof Error ? err.message : 'Failed to load data');
        }
      }
    },
    [fetcher, pageSize],
  );

  const refresh = useCallback(async () => {
    setIsRefreshing(true);
    await fetchPage(1, false);
    if (isMounted.current) setIsRefreshing(false);
  }, [fetchPage]);

  const loadMore = useCallback(async () => {
    if (!hasMore || isLoadingMore || isLoading) return;
    setIsLoadingMore(true);
    await fetchPage(page, true);
    if (isMounted.current) setIsLoadingMore(false);
  }, [hasMore, isLoadingMore, isLoading, page, fetchPage]);

  const retry = useCallback(async () => {
    setIsLoading(true);
    setError(null);
    await fetchPage(1, false);
    if (isMounted.current) setIsLoading(false);
  }, [fetchPage]);

  // Initial load
  useEffect(() => {
    if (autoLoad) {
      fetchPage(1, false).then(() => {
        if (isMounted.current) setIsLoading(false);
      });
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return {
    data,
    isLoading,
    isRefreshing,
    isLoadingMore,
    error,
    hasMore,
    page,
    refresh,
    loadMore,
    retry,
  };
}

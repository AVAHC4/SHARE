// ─── Transfer Store ────────────────────────────────────────────
// Manages active transfers, history, and progress polling

import { create } from 'zustand';
import { transferApi } from '@/api/transfer';
import { TransferState } from '@/types';
import type { TransferSession, TransferProgress } from '@/types';

interface TransferStoreState {
  // State
  activeTransfers: TransferSession[];
  history: TransferSession[];
  incomingRequest: TransferSession | null;
  isLoading: boolean;
  error: string | null;

  // History pagination
  historyPage: number;
  historyHasMore: boolean;

  // Progress polling
  _pollingIntervals: Map<string, ReturnType<typeof setInterval>>;

  // Actions
  loadActiveTransfers: () => Promise<void>;
  loadHistory: (reset?: boolean) => Promise<void>;
  loadMoreHistory: () => Promise<void>;
  startTransfer: (
    deviceId: string,
    files: { uri: string; name: string; size: number }[],
  ) => Promise<string | null>;
  acceptTransfer: (transferId: string, savePath: string) => Promise<void>;
  rejectTransfer: (transferId: string) => Promise<void>;
  cancelTransfer: (transferId: string) => Promise<void>;
  pauseTransfer: (transferId: string) => Promise<void>;
  resumeTransfer: (transferId: string) => Promise<void>;
  setIncomingRequest: (session: TransferSession | null) => void;
  updateProgress: (transferId: string, progress: TransferProgress) => void;
  startPolling: (transferId: string) => void;
  stopPolling: (transferId: string) => void;
  stopAllPolling: () => void;
  clearError: () => void;
}

const TERMINAL_STATES: TransferState[] = [
  TransferState.Completed,
  TransferState.Failed,
  TransferState.Cancelled,
];

export const useTransferStore = create<TransferStoreState>((set, get) => ({
  activeTransfers: [],
  history: [],
  incomingRequest: null,
  isLoading: false,
  error: null,
  historyPage: 1,
  historyHasMore: true,
  _pollingIntervals: new Map(),

  loadActiveTransfers: async () => {
    try {
      set({ isLoading: true, error: null });
      const active = await transferApi.getActive();
      set({ activeTransfers: active, isLoading: false });
    } catch (err) {
      set({
        isLoading: false,
        error: err instanceof Error ? err.message : 'Failed to load transfers',
      });
    }
  },

  loadHistory: async (reset = false) => {
    try {
      const page = reset ? 1 : get().historyPage;
      set({ isLoading: true, error: null });
      const result = await transferApi.getHistory(page);
      set({
        history: reset ? result.data : [...get().history, ...result.data],
        historyPage: page + 1,
        historyHasMore: result.hasNextPage,
        isLoading: false,
      });
    } catch (err) {
      set({
        isLoading: false,
        error: err instanceof Error ? err.message : 'Failed to load history',
      });
    }
  },

  loadMoreHistory: async () => {
    if (get().isLoading || !get().historyHasMore) return;
    await get().loadHistory();
  },

  startTransfer: async (deviceId, files) => {
    try {
      set({ error: null });
      const session = await transferApi.startTransfer(deviceId, files);
      set({ activeTransfers: [...get().activeTransfers, session] });
      get().startPolling(session.id);
      return session.id;
    } catch (err) {
      set({ error: err instanceof Error ? err.message : 'Failed to start transfer' });
      return null;
    }
  },

  acceptTransfer: async (transferId, savePath) => {
    try {
      set({ error: null, incomingRequest: null });
      const session = await transferApi.acceptTransfer(transferId, savePath);
      set({ activeTransfers: [...get().activeTransfers, session] });
      get().startPolling(transferId);
    } catch (err) {
      set({ error: err instanceof Error ? err.message : 'Failed to accept transfer' });
    }
  },

  rejectTransfer: async (transferId) => {
    try {
      await transferApi.rejectTransfer(transferId);
      set({ incomingRequest: null });
    } catch (err) {
      set({ error: err instanceof Error ? err.message : 'Failed to reject transfer' });
    }
  },

  cancelTransfer: async (transferId) => {
    try {
      await transferApi.cancelTransfer(transferId);
      get().stopPolling(transferId);
      set({
        activeTransfers: get().activeTransfers.filter((t) => t.id !== transferId),
      });
    } catch (err) {
      set({ error: err instanceof Error ? err.message : 'Failed to cancel transfer' });
    }
  },

  pauseTransfer: async (transferId) => {
    try {
      await transferApi.pauseTransfer(transferId);
    } catch (err) {
      set({ error: err instanceof Error ? err.message : 'Failed to pause transfer' });
    }
  },

  resumeTransfer: async (transferId) => {
    try {
      await transferApi.resumeTransfer(transferId);
      get().startPolling(transferId);
    } catch (err) {
      set({ error: err instanceof Error ? err.message : 'Failed to resume transfer' });
    }
  },

  setIncomingRequest: (session) => set({ incomingRequest: session }),

  updateProgress: (transferId, progress) => {
    set({
      activeTransfers: get().activeTransfers.map((t) =>
        t.id === transferId ? { ...t, progress } : t,
      ),
    });

    // Auto-stop polling when terminal
    if (TERMINAL_STATES.includes(progress.state)) {
      get().stopPolling(transferId);
    }
  },

  startPolling: (transferId) => {
    const existing = get()._pollingIntervals;
    if (existing.has(transferId)) return;

    const interval = setInterval(async () => {
      try {
        const progress = await transferApi.getProgress(transferId);
        get().updateProgress(transferId, progress);
      } catch {
        // swallow — will retry on next tick
      }
    }, 500); // 500ms poll for smooth UI

    existing.set(transferId, interval);
    set({ _pollingIntervals: new Map(existing) });
  },

  stopPolling: (transferId) => {
    const existing = get()._pollingIntervals;
    const interval = existing.get(transferId);
    if (interval) {
      clearInterval(interval);
      existing.delete(transferId);
      set({ _pollingIntervals: new Map(existing) });
    }
  },

  stopAllPolling: () => {
    const existing = get()._pollingIntervals;
    existing.forEach((interval) => clearInterval(interval));
    set({ _pollingIntervals: new Map() });
  },

  clearError: () => set({ error: null }),
}));

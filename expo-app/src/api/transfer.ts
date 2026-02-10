// ─── Transfer API ──────────────────────────────────────────────

import { api } from './client';
import type {
  TransferSession,
  TransferProgress,
  TransferStats,
  PaginatedResponse,
  FileEntryMeta,
} from '@/types';

export const transferApi = {
  /** Start a new file transfer to a paired device */
  async startTransfer(
    deviceId: string,
    files: { uri: string; name: string; size: number }[],
  ): Promise<TransferSession> {
    return api.post<TransferSession>('/api/v1/transfers', { deviceId, files });
  },

  /** Accept an incoming transfer request */
  async acceptTransfer(transferId: string, savePath: string): Promise<TransferSession> {
    return api.post<TransferSession>(`/api/v1/transfers/${transferId}/accept`, { savePath });
  },

  /** Reject an incoming transfer */
  async rejectTransfer(transferId: string): Promise<void> {
    return api.post(`/api/v1/transfers/${transferId}/reject`);
  },

  /** Cancel an in-progress transfer */
  async cancelTransfer(transferId: string): Promise<void> {
    return api.post(`/api/v1/transfers/${transferId}/cancel`);
  },

  /** Pause an in-progress transfer */
  async pauseTransfer(transferId: string): Promise<void> {
    return api.post(`/api/v1/transfers/${transferId}/pause`);
  },

  /** Resume a paused transfer */
  async resumeTransfer(transferId: string): Promise<void> {
    return api.post(`/api/v1/transfers/${transferId}/resume`);
  },

  /** Get current progress of a transfer */
  async getProgress(transferId: string): Promise<TransferProgress> {
    return api.get<TransferProgress>(`/api/v1/transfers/${transferId}/progress`);
  },

  /** Get final stats of a completed transfer */
  async getStats(transferId: string): Promise<TransferStats> {
    return api.get<TransferStats>(`/api/v1/transfers/${transferId}/stats`);
  },

  /** Get file manifest for a transfer */
  async getManifest(transferId: string): Promise<FileEntryMeta[]> {
    return api.get<FileEntryMeta[]>(`/api/v1/transfers/${transferId}/manifest`);
  },

  /** Get paginated transfer history */
  async getHistory(page = 1, pageSize = 20): Promise<PaginatedResponse<TransferSession>> {
    return api.paginated<TransferSession>('/api/v1/transfers/history', page, pageSize);
  },

  /** Get active transfers */
  async getActive(): Promise<TransferSession[]> {
    return api.get<TransferSession[]>('/api/v1/transfers/active');
  },
};

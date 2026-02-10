// ─── Discovery API ─────────────────────────────────────────────

import { api } from './client';
import type { DeviceInfo, PaginatedResponse } from '@/types';

export const discoveryApi = {
  /** Get all devices currently visible on the network */
  async getDevices(): Promise<DeviceInfo[]> {
    return api.get<DeviceInfo[]>('/api/v1/discovery/devices');
  },

  /** Get devices with pagination (for history / known devices) */
  async getKnownDevices(page = 1, pageSize = 20): Promise<PaginatedResponse<DeviceInfo>> {
    return api.paginated<DeviceInfo>('/api/v1/discovery/known', page, pageSize);
  },

  /** Get a specific device's info */
  async getDevice(deviceId: string): Promise<DeviceInfo> {
    return api.get<DeviceInfo>(`/api/v1/discovery/devices/${deviceId}`);
  },

  /** Initiate pairing with a device via QR code data */
  async pairWithDevice(
    deviceId: string,
    qrPayload: string,
  ): Promise<{ sessionId: string; paired: boolean }> {
    return api.post('/api/v1/discovery/pair', { deviceId, qrPayload });
  },

  /** Unpair / forget a known device */
  async forgetDevice(deviceId: string): Promise<void> {
    return api.delete(`/api/v1/discovery/known/${deviceId}`);
  },

  /** Trigger a manual mDNS re-scan */
  async rescan(): Promise<void> {
    return api.post('/api/v1/discovery/rescan');
  },
};

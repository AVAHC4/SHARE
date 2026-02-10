// ─── Device Store ──────────────────────────────────────────────
// Manages discovered & known devices

import { create } from 'zustand';
import { discoveryApi } from '@/api/discovery';
import type { DeviceInfo, DeviceId } from '@/types';

interface DeviceState {
  // State
  nearbyDevices: DeviceInfo[];
  knownDevices: DeviceInfo[];
  selectedDeviceId: DeviceId | null;
  isScanning: boolean;
  isLoadingKnown: boolean;
  error: string | null;

  // Pagination for known devices
  knownPage: number;
  knownHasMore: boolean;

  // Actions
  scanForDevices: () => Promise<void>;
  loadKnownDevices: (reset?: boolean) => Promise<void>;
  loadMoreKnown: () => Promise<void>;
  selectDevice: (id: DeviceId | null) => void;
  pairWithDevice: (deviceId: string, qrPayload: string) => Promise<boolean>;
  forgetDevice: (deviceId: string) => Promise<void>;
  clearError: () => void;
}

export const useDeviceStore = create<DeviceState>((set, get) => ({
  nearbyDevices: [],
  knownDevices: [],
  selectedDeviceId: null,
  isScanning: false,
  isLoadingKnown: false,
  error: null,
  knownPage: 1,
  knownHasMore: true,

  scanForDevices: async () => {
    if (get().isScanning) return;
    try {
      set({ isScanning: true, error: null });
      const devices = await discoveryApi.getDevices();
      set({
        nearbyDevices: devices.map((d) => ({ ...d, lastSeen: Date.now() })),
        isScanning: false,
      });
    } catch (err) {
      set({
        isScanning: false,
        error: err instanceof Error ? err.message : 'Scan failed',
      });
    }
  },

  loadKnownDevices: async (reset = false) => {
    try {
      const page = reset ? 1 : get().knownPage;
      set({ isLoadingKnown: true, error: null });
      const result = await discoveryApi.getKnownDevices(page);
      set({
        knownDevices: reset
          ? result.data
          : [...get().knownDevices, ...result.data],
        knownPage: page + 1,
        knownHasMore: result.hasNextPage,
        isLoadingKnown: false,
      });
    } catch (err) {
      set({
        isLoadingKnown: false,
        error: err instanceof Error ? err.message : 'Failed to load devices',
      });
    }
  },

  loadMoreKnown: async () => {
    if (get().isLoadingKnown || !get().knownHasMore) return;
    await get().loadKnownDevices();
  },

  selectDevice: (id) => set({ selectedDeviceId: id }),

  pairWithDevice: async (deviceId, qrPayload) => {
    try {
      set({ error: null });
      const result = await discoveryApi.pairWithDevice(deviceId, qrPayload);
      if (result.paired) {
        // Refresh known devices
        await get().loadKnownDevices(true);
      }
      return result.paired;
    } catch (err) {
      set({ error: err instanceof Error ? err.message : 'Pairing failed' });
      return false;
    }
  },

  forgetDevice: async (deviceId) => {
    try {
      await discoveryApi.forgetDevice(deviceId);
      set({
        knownDevices: get().knownDevices.filter((d) => d.deviceId !== deviceId),
      });
    } catch (err) {
      set({ error: err instanceof Error ? err.message : 'Failed to forget device' });
    }
  },

  clearError: () => set({ error: null }),
}));

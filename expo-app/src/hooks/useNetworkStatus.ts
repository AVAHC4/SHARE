// ─── useNetworkStatus Hook ─────────────────────────────────────

import { useState, useEffect } from 'react';
import * as Network from 'expo-network';

interface NetworkStatus {
  isConnected: boolean;
  isWifi: boolean;
  type: Network.NetworkStateType | null;
}

export function useNetworkStatus(): NetworkStatus {
  const [status, setStatus] = useState<NetworkStatus>({
    isConnected: true,
    isWifi: false,
    type: null,
  });

  useEffect(() => {
    let mounted = true;

    async function check() {
      try {
        const state = await Network.getNetworkStateAsync();
        if (mounted) {
          setStatus({
            isConnected: state.isConnected ?? false,
            isWifi: state.type === Network.NetworkStateType.WIFI,
            type: state.type ?? null,
          });
        }
      } catch {
        // Silently handle — assume connected
      }
    }

    check();
    const interval = setInterval(check, 5000);

    return () => {
      mounted = false;
      clearInterval(interval);
    };
  }, []);

  return status;
}

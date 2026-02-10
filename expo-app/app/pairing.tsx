// ─── Pairing Screen (Modal) ────────────────────────────────────
// QR code scanning for device pairing

import React, { useCallback, useState } from 'react';
import { View, StyleSheet, Alert } from 'react-native';
import { useRouter } from 'expo-router';
import { useDeviceStore } from '@/store/useDeviceStore';
import { useThemeColors } from '@/hooks/useThemeColors';
import { QRScanner } from '@/components/QRScanner';
import { LoadingOverlay } from '@/components/LoadingOverlay';
import '@/theme';
import type { QrPairingData } from '@/types';

export default function PairingScreen() {
  const router = useRouter();
  const colors = useThemeColors();
  const pairWithDevice = useDeviceStore((s) => s.pairWithDevice);
  const [isPairing, setIsPairing] = useState(false);

  const handleScan = useCallback(
    async (data: string) => {
      try {
        const payload: QrPairingData = JSON.parse(data);

        if (payload.v !== 1 || !payload.pk || !payload.id) {
          Alert.alert('Invalid QR Code', 'This does not look like a SwiftDrop pairing code.');
          return;
        }

        setIsPairing(true);
        const success = await pairWithDevice(payload.id, data);

        if (success) {
          Alert.alert(
            'Paired Successfully',
            `Connected to ${payload.name}`,
            [{ text: 'OK', onPress: () => router.back() }],
          );
        } else {
          Alert.alert('Pairing Failed', 'Could not establish a secure connection. Try again.');
        }
      } catch {
        Alert.alert('Invalid QR Code', 'Could not parse the QR code data.');
      } finally {
        setIsPairing(false);
      }
    },
    [pairWithDevice, router],
  );

  const handleClose = useCallback(() => {
    router.back();
  }, [router]);

  return (
    <View style={[styles.container, { backgroundColor: colors.background }]}>
      <QRScanner onScan={handleScan} onClose={handleClose} />
      {isPairing && <LoadingOverlay fullScreen message="Pairing..." />}
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
  },
});

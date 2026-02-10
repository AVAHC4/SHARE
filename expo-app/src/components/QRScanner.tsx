// ─── QRScanner Component ───────────────────────────────────────
// Camera-based QR scanner for device pairing

import React, { memo, useState, useCallback } from 'react';
import { View, Text, StyleSheet, Dimensions } from 'react-native';
import { CameraView, useCameraPermissions } from 'expo-camera';
import { useThemeColors } from '@/hooks/useThemeColors';
import { Button } from './Button';
import { spacing, typography, radius } from '@/theme';

interface QRScannerProps {
  onScan: (data: string) => void;
  onClose: () => void;
}

const SCAN_SIZE = Dimensions.get('window').width * 0.7;

export const QRScanner = memo(function QRScanner({ onScan, onClose }: QRScannerProps) {
  const colors = useThemeColors();
  const [permission, requestPermission] = useCameraPermissions();
  const [scanned, setScanned] = useState(false);

  const handleBarCodeScanned = useCallback(
    ({ data }: { data: string }) => {
      if (scanned) return;
      setScanned(true);
      onScan(data);
    },
    [scanned, onScan],
  );

  if (!permission) {
    return null;
  }

  if (!permission.granted) {
    return (
      <View style={[styles.permissionContainer, { backgroundColor: colors.background }]}>
        <Text style={[typography.title3, { color: colors.text, textAlign: 'center' }]}>
          Camera Permission Required
        </Text>
        <Text
          style={[
            typography.subhead,
            { color: colors.textSecondary, textAlign: 'center', marginTop: spacing.sm },
          ]}
        >
          SwiftDrop needs camera access to scan the pairing QR code from the other device.
        </Text>
        <View style={styles.permissionButtons}>
          <Button title="Grant Access" onPress={requestPermission} variant="primary" />
          <Button title="Cancel" onPress={onClose} variant="ghost" />
        </View>
      </View>
    );
  }

  return (
    <View style={styles.container}>
      <CameraView
        style={StyleSheet.absoluteFill}
        barcodeScannerSettings={{
          barcodeTypes: ['qr'],
        }}
        onBarcodeScanned={scanned ? undefined : handleBarCodeScanned}
      />

      {/* Overlay with cutout */}
      <View style={styles.overlay}>
        <View style={[styles.overlayTop, { backgroundColor: colors.overlay }]} />
        <View style={styles.middleRow}>
          <View style={[styles.overlaySide, { backgroundColor: colors.overlay }]} />
          <View style={[styles.scanWindow, { borderColor: colors.primary }]}>
            {/* Corner brackets */}
            <View style={[styles.corner, styles.cornerTL, { borderColor: colors.primary }]} />
            <View style={[styles.corner, styles.cornerTR, { borderColor: colors.primary }]} />
            <View style={[styles.corner, styles.cornerBL, { borderColor: colors.primary }]} />
            <View style={[styles.corner, styles.cornerBR, { borderColor: colors.primary }]} />
          </View>
          <View style={[styles.overlaySide, { backgroundColor: colors.overlay }]} />
        </View>
        <View style={[styles.overlayBottom, { backgroundColor: colors.overlay }]}>
          <Text style={[typography.subhead, { color: '#FFFFFF', textAlign: 'center' }]}>
            Align the QR code within the frame
          </Text>
          <Button
            title="Cancel"
            onPress={onClose}
            variant="ghost"
            textStyle={{ color: '#FFFFFF' }}
            style={{ marginTop: spacing.lg }}
          />
          {scanned && (
            <Button
              title="Scan Again"
              onPress={() => setScanned(false)}
              variant="outline"
              style={{ marginTop: spacing.sm }}
              textStyle={{ color: '#FFFFFF' }}
            />
          )}
        </View>
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  container: {
    flex: 1,
  },
  overlay: {
    ...StyleSheet.absoluteFillObject,
  },
  overlayTop: {
    flex: 1,
  },
  middleRow: {
    flexDirection: 'row',
    height: SCAN_SIZE,
  },
  overlaySide: {
    flex: 1,
  },
  scanWindow: {
    width: SCAN_SIZE,
    height: SCAN_SIZE,
    borderWidth: 1,
    position: 'relative',
  },
  overlayBottom: {
    flex: 1,
    alignItems: 'center',
    paddingTop: spacing['2xl'],
  },
  corner: {
    position: 'absolute',
    width: 24,
    height: 24,
    borderWidth: 3,
  },
  cornerTL: {
    top: -1,
    left: -1,
    borderRightWidth: 0,
    borderBottomWidth: 0,
  },
  cornerTR: {
    top: -1,
    right: -1,
    borderLeftWidth: 0,
    borderBottomWidth: 0,
  },
  cornerBL: {
    bottom: -1,
    left: -1,
    borderRightWidth: 0,
    borderTopWidth: 0,
  },
  cornerBR: {
    bottom: -1,
    right: -1,
    borderLeftWidth: 0,
    borderTopWidth: 0,
  },
  permissionContainer: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    padding: spacing['2xl'],
  },
  permissionButtons: {
    gap: spacing.sm,
    marginTop: spacing.xl,
    width: '100%',
  },
});

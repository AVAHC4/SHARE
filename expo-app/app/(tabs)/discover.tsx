// ─── Discover Screen ───────────────────────────────────────────
// Shows nearby devices and enables pairing / sending

import React, { useCallback, useEffect, useMemo } from 'react';
import {
  View,
  Text,
  FlatList,
  RefreshControl,
  StyleSheet,
  type ListRenderItemInfo,
} from 'react-native';
import { useRouter } from 'expo-router';
import { Feather } from '@expo/vector-icons';
import * as DocumentPicker from 'expo-document-picker';
import { useDeviceStore } from '@/store/useDeviceStore';
import { useTransferStore } from '@/store/useTransferStore';
import { useThemeColors } from '@/hooks/useThemeColors';
import { DeviceCard } from '@/components/DeviceCard';
import { EmptyState } from '@/components/EmptyState';
import { Button } from '@/components/Button';
import { spacing, typography } from '@/theme';
import type { DeviceInfo } from '@/types';

// ─── Stable keyExtractor (avoids inline function) ──────────────
const keyExtractor = (item: DeviceInfo) => item.deviceId;

// ─── Optimized window size for ~5 visible items ────────────────
const WINDOW_SIZE = 11;
const MAX_TO_RENDER = 10;
const ITEM_HEIGHT = 100; // approx

export default function DiscoverScreen() {
  const router = useRouter();
  const colors = useThemeColors();

  const nearbyDevices = useDeviceStore((s) => s.nearbyDevices);
  const isScanning = useDeviceStore((s) => s.isScanning);
  const scanForDevices = useDeviceStore((s) => s.scanForDevices);
  const error = useDeviceStore((s) => s.error);

  const startTransfer = useTransferStore((s) => s.startTransfer);

  // Auto-scan on mount and every 10s
  useEffect(() => {
    scanForDevices();
    const interval = setInterval(scanForDevices, 10_000);
    return () => clearInterval(interval);
  }, [scanForDevices]);

  // ─── Handlers (stable refs) ──────────────────────────────────

  const handleDevicePress = useCallback(
    async (device: DeviceInfo) => {
      if (device.status !== 'idle') return;

      try {
        const result = await DocumentPicker.getDocumentAsync({
          multiple: true,
          copyToCacheDirectory: true,
        });

        if (result.canceled || result.assets.length === 0) return;

        const files = result.assets.map((a) => ({
          uri: a.uri,
          name: a.name ?? 'unknown',
          size: a.size ?? 0,
        }));

        await startTransfer(device.deviceId, files);
        router.push('/transfers');
      } catch {
        // User cancelled or error
      }
    },
    [startTransfer, router],
  );

  const handlePairPress = useCallback(() => {
    router.push('/pairing');
  }, [router]);

  // ─── getItemLayout for fixed-height optimization ─────────────

  const getItemLayout = useCallback(
    (_data: ArrayLike<DeviceInfo> | null | undefined, index: number) => ({
      length: ITEM_HEIGHT,
      offset: ITEM_HEIGHT * index,
      index,
    }),
    [],
  );

  // ─── Render item (extracted & memoized) ──────────────────────

  const renderItem = useCallback(
    ({ item }: ListRenderItemInfo<DeviceInfo>) => (
      <DeviceCard device={item} onPress={handleDevicePress} />
    ),
    [handleDevicePress],
  );

  // ─── Sorted devices (idle first) ────────────────────────────

  const sortedDevices = useMemo(
    () =>
      [...nearbyDevices].sort((a, b) => {
        if (a.status === 'idle' && b.status !== 'idle') return -1;
        if (a.status !== 'idle' && b.status === 'idle') return 1;
        return b.lastSeen - a.lastSeen;
      }),
    [nearbyDevices],
  );

  // ─── List header ────────────────────────────────────────────

  const ListHeader = useMemo(
    () => (
      <View style={styles.header}>
        <View>
          <Text style={[typography.largeTitle, { color: colors.text }]}>Discover</Text>
          <Text style={[typography.subhead, { color: colors.textSecondary, marginTop: spacing.xs }]}>
            {sortedDevices.length} device{sortedDevices.length === 1 ? '' : 's'} nearby
          </Text>
        </View>
        <Button
          title="Pair"
          onPress={handlePairPress}
          variant="outline"
          size="sm"
          icon={<Feather name="maximize" size={16} color={colors.primary} />}
        />
      </View>
    ),
    [sortedDevices.length, colors, handlePairPress],
  );

  // ─── Empty component ─────────────────────────────────────────

  const ListEmpty = useMemo(() => {
    if (isScanning) return null;
    return (
      <EmptyState
        icon="radio"
        title="No Devices Found"
        subtitle="Make sure both devices are on the same Wi-Fi network and SwiftDrop is running."
        actionLabel="Scan Again"
        onAction={scanForDevices}
      />
    );
  }, [isScanning, scanForDevices]);

  // ─── Error banner ────────────────────────────────────────────

  const ErrorBanner = error ? (
    <View style={[styles.errorBanner, { backgroundColor: colors.error + '15' }]}>
      <Feather name="alert-circle" size={16} color={colors.error} />
      <Text style={[typography.footnote, { color: colors.error, flex: 1 }]}>{error}</Text>
      <Button title="Retry" onPress={scanForDevices} variant="ghost" size="sm" />
    </View>
  ) : null;

  return (
    <View style={[styles.container, { backgroundColor: colors.background }]}>
      {ErrorBanner}
      <FlatList<DeviceInfo>
        data={sortedDevices}
        renderItem={renderItem}
        keyExtractor={keyExtractor}
        ListHeaderComponent={ListHeader}
        ListEmptyComponent={ListEmpty}
        getItemLayout={getItemLayout}
        windowSize={WINDOW_SIZE}
        maxToRenderPerBatch={MAX_TO_RENDER}
        initialNumToRender={8}
        updateCellsBatchingPeriod={50}
        removeClippedSubviews
        refreshControl={
          <RefreshControl
            refreshing={isScanning}
            onRefresh={scanForDevices}
            tintColor={colors.primary}
          />
        }
        contentContainerStyle={sortedDevices.length === 0 ? styles.emptyContent : undefined}
        showsVerticalScrollIndicator={false}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
  },
  header: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'flex-end',
    paddingHorizontal: spacing.base,
    paddingTop: spacing.xl,
    paddingBottom: spacing.base,
  },
  emptyContent: {
    flexGrow: 1,
  },
  errorBanner: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: spacing.sm,
    paddingVertical: spacing.sm,
    paddingHorizontal: spacing.base,
    marginHorizontal: spacing.base,
    marginTop: spacing.sm,
    borderRadius: 8,
  },
});

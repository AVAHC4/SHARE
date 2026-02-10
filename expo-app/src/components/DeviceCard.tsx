// ─── DeviceCard Component ──────────────────────────────────────
// Shows a discovered or known device with status indicator

import React, { memo, useCallback } from 'react';
import { View, Text, Pressable, StyleSheet } from 'react-native';
import { Feather } from '@expo/vector-icons';
import * as Haptics from 'expo-haptics';
import { useThemeColors } from '@/hooks/useThemeColors';
import { spacing, radius, typography, shadows, layout } from '@/theme';
import { deviceColor, formatRelativeTime } from '@/utils/format';
import type { DeviceInfo, DeviceStatus } from '@/types';

interface DeviceCardProps {
  device: DeviceInfo;
  onPress: (device: DeviceInfo) => void;
  onLongPress?: (device: DeviceInfo) => void;
}

const STATUS_LABELS: Record<DeviceStatus, string> = {
  idle: 'Available',
  busy: 'Busy',
  receiving: 'Receiving',
};

export const DeviceCard = memo(
  function DeviceCard({ device, onPress, onLongPress }: DeviceCardProps) {
    const colors = useThemeColors();
    const avatarColor = deviceColor(device.deviceId);

    const statusColor = {
      idle: colors.statusIdle,
      busy: colors.statusBusy,
      receiving: colors.statusReceiving,
    }[device.status];

    const handlePress = useCallback(() => {
      Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
      onPress(device);
    }, [device, onPress]);

    const handleLongPress = useCallback(() => {
      if (onLongPress) {
        Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Medium);
        onLongPress(device);
      }
    }, [device, onLongPress]);

    const initial = device.deviceName.charAt(0).toUpperCase();

    return (
      <Pressable
        onPress={handlePress}
        onLongPress={handleLongPress}
        hitSlop={layout.hitSlop}
        style={({ pressed }) => [
          styles.container,
          {
            backgroundColor: pressed ? colors.surface : colors.card,
            borderColor: colors.borderSubtle,
          },
          shadows.sm,
        ]}
      >
        {/* Avatar */}
        <View style={[styles.avatar, { backgroundColor: avatarColor + '20' }]}>
          <Text style={[styles.avatarText, { color: avatarColor }]}>{initial}</Text>
          <View
            style={[
              styles.statusDot,
              { backgroundColor: statusColor, borderColor: colors.card },
            ]}
          />
        </View>

        {/* Info */}
        <View style={styles.info}>
          <Text style={[typography.headline, { color: colors.text }]} numberOfLines={1}>
            {device.deviceName}
          </Text>
          <Text style={[typography.footnote, { color: colors.textSecondary }]}>
            {STATUS_LABELS[device.status]} · {formatRelativeTime(device.lastSeen)}
          </Text>
          <View style={styles.caps}>
            {device.capabilities.map((cap) => (
              <View
                key={cap}
                style={[styles.badge, { backgroundColor: colors.surface }]}
              >
                <Text style={[typography.caption2, { color: colors.textSecondary }]}>
                  {cap.toUpperCase()}
                </Text>
              </View>
            ))}
          </View>
        </View>

        {/* Chevron */}
        <Feather name="chevron-right" size={20} color={colors.textTertiary} />
      </Pressable>
    );
  },
  (prev, next) =>
    prev.device.deviceId === next.device.deviceId &&
    prev.device.status === next.device.status &&
    prev.device.lastSeen === next.device.lastSeen,
);

const styles = StyleSheet.create({
  container: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingVertical: spacing.md,
    paddingHorizontal: spacing.base,
    borderRadius: radius.lg,
    borderWidth: 1,
    marginHorizontal: spacing.base,
    marginBottom: spacing.sm,
  },
  avatar: {
    width: 48,
    height: 48,
    borderRadius: 24,
    alignItems: 'center',
    justifyContent: 'center',
    position: 'relative',
  },
  avatarText: {
    fontSize: 20,
    fontWeight: '700',
  },
  statusDot: {
    position: 'absolute',
    bottom: 0,
    right: 0,
    width: 14,
    height: 14,
    borderRadius: 7,
    borderWidth: 2,
  },
  info: {
    flex: 1,
    marginLeft: spacing.md,
    marginRight: spacing.sm,
  },
  caps: {
    flexDirection: 'row',
    gap: spacing.xs,
    marginTop: spacing.xs,
  },
  badge: {
    paddingHorizontal: spacing.xs,
    paddingVertical: 2,
    borderRadius: radius.sm,
  },
});

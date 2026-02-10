// ─── NetworkBanner Component ───────────────────────────────────
// Shows a banner when offline

import React, { memo } from 'react';
import { View, Text, StyleSheet } from 'react-native';
import Animated, { FadeIn, FadeOut } from 'react-native-reanimated';
import { Feather } from '@expo/vector-icons';
import { useNetworkStatus } from '@/hooks/useNetworkStatus';
import { spacing, typography } from '@/theme';

export const NetworkBanner = memo(function NetworkBanner() {
  const { isConnected, isWifi } = useNetworkStatus();

  if (isConnected && isWifi) return null;

  const message = !isConnected
    ? 'No network connection'
    : 'Not connected to Wi-Fi — transfers require a local network';

  const bgColor = !isConnected ? '#DC2626' : '#F59E0B';

  return (
    <Animated.View
      entering={FadeIn.duration(200)}
      exiting={FadeOut.duration(200)}
      style={[styles.banner, { backgroundColor: bgColor }]}
    >
      <Feather name={!isConnected ? 'wifi-off' : 'alert-triangle'} size={16} color="#FFF" />
      <Text style={[typography.caption1, styles.text]}>{message}</Text>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  banner: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingVertical: spacing.xs,
    paddingHorizontal: spacing.base,
    gap: spacing.sm,
  },
  text: {
    color: '#FFFFFF',
    flex: 1,
  },
});

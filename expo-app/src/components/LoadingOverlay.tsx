// ─── LoadingOverlay Component ──────────────────────────────────

import React, { memo } from 'react';
import { View, ActivityIndicator, Text, StyleSheet } from 'react-native';
import { useThemeColors } from '@/hooks/useThemeColors';
import { spacing, typography } from '@/theme';

interface LoadingOverlayProps {
  message?: string;
  fullScreen?: boolean;
}

export const LoadingOverlay = memo(function LoadingOverlay({
  message,
  fullScreen = false,
}: LoadingOverlayProps) {
  const colors = useThemeColors();

  if (fullScreen) {
    return (
      <View style={[styles.fullScreen, { backgroundColor: colors.overlay }]}>
        <View style={[styles.card, { backgroundColor: colors.surfaceElevated }]}>
          <ActivityIndicator size="large" color={colors.primary} />
          {message ? (
            <Text style={[typography.subhead, { color: colors.text, marginTop: spacing.md }]}>
              {message}
            </Text>
          ) : null}
        </View>
      </View>
    );
  }

  return (
    <View style={styles.inline}>
      <ActivityIndicator size="small" color={colors.primary} />
      {message ? (
        <Text style={[typography.footnote, { color: colors.textSecondary, marginLeft: spacing.sm }]}>
          {message}
        </Text>
      ) : null}
    </View>
  );
});

const styles = StyleSheet.create({
  fullScreen: {
    ...StyleSheet.absoluteFillObject,
    alignItems: 'center',
    justifyContent: 'center',
    zIndex: 999,
  },
  card: {
    padding: spacing['2xl'],
    borderRadius: 16,
    alignItems: 'center',
    minWidth: 120,
  },
  inline: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    padding: spacing.base,
  },
});

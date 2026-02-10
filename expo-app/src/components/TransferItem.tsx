// ─── TransferItem Component ────────────────────────────────────
// Renders a single active or historical transfer row

import React, { memo, useCallback, useMemo } from 'react';
import { View, Text, Pressable, StyleSheet } from 'react-native';
import { Feather } from '@expo/vector-icons';
import { useThemeColors } from '@/hooks/useThemeColors';
import { ProgressBar } from './ProgressBar';
import { spacing, radius, typography, shadows, layout } from '@/theme';
import {
  formatBytes,
  formatThroughput,
  formatEta,
  formatPercent,
  truncateFilename,
} from '@/utils/format';
import type { TransferSession, TransferState } from '@/types';

interface TransferItemProps {
  session: TransferSession;
  onPress?: (session: TransferSession) => void;
  onAction?: (session: TransferSession, action: 'pause' | 'resume' | 'cancel') => void;
}

const STATE_ICON: Record<TransferState, keyof typeof Feather.glyphMap> = {
  preparing: 'loader',
  in_progress: 'upload-cloud',
  paused: 'pause-circle',
  resuming: 'refresh-cw',
  verifying: 'check-circle',
  completed: 'check-circle',
  failed: 'alert-circle',
  cancelled: 'x-circle',
};

const STATE_LABEL: Record<TransferState, string> = {
  preparing: 'Preparing…',
  in_progress: 'Transferring',
  paused: 'Paused',
  resuming: 'Resuming…',
  verifying: 'Verifying…',
  completed: 'Completed',
  failed: 'Failed',
  cancelled: 'Cancelled',
};

export const TransferItem = memo(
  function TransferItem({ session, onPress, onAction }: TransferItemProps) {
    const colors = useThemeColors();
    const { progress, peerDevice, direction } = session;

    const stateColor = useMemo(() => {
      switch (progress.state) {
        case 'completed':
          return colors.success;
        case 'failed':
          return colors.error;
        case 'cancelled':
          return colors.textTertiary;
        case 'paused':
          return colors.warning;
        default:
          return colors.primary;
      }
    }, [progress.state, colors]);

    const progressRatio =
      progress.totalBytes > 0 ? progress.bytesTransferred / progress.totalBytes : 0;

    const isActive = ['in_progress', 'preparing', 'resuming'].includes(progress.state);
    const isPaused = progress.state === 'paused';
    const showProgress = isActive || isPaused;

    const handlePress = useCallback(() => {
      onPress?.(session);
    }, [session, onPress]);

    const handleAction = useCallback(
      (action: 'pause' | 'resume' | 'cancel') => {
        onAction?.(session, action);
      },
      [session, onAction],
    );

    return (
      <Pressable
        onPress={handlePress}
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
        {/* Icon */}
        <View style={[styles.iconWrap, { backgroundColor: stateColor + '18' }]}>
          <Feather
            name={direction === 'send' ? 'arrow-up-circle' : 'arrow-down-circle'}
            size={24}
            color={stateColor}
          />
        </View>

        {/* Content */}
        <View style={styles.content}>
          <View style={styles.header}>
            <Text style={[typography.headline, { color: colors.text, flex: 1 }]} numberOfLines={1}>
              {peerDevice.deviceName}
            </Text>
            <Text style={[typography.caption1, { color: stateColor }]}>
              {STATE_LABEL[progress.state]}
            </Text>
          </View>

          {/* Current file */}
          {progress.currentFile ? (
            <Text style={[typography.footnote, { color: colors.textSecondary }]} numberOfLines={1}>
              {truncateFilename(progress.currentFile)} ·{' '}
              {progress.filesTransferred}/{progress.totalFiles} files
            </Text>
          ) : null}

          {/* Progress bar */}
          {showProgress ? (
            <View style={styles.progressRow}>
              <ProgressBar progress={progressRatio} height={4} fillColor={stateColor} />
              <View style={styles.statsRow}>
                <Text style={[typography.caption2, { color: colors.textSecondary }]}>
                  {formatBytes(progress.bytesTransferred)} / {formatBytes(progress.totalBytes)}{' '}
                  ({formatPercent(progressRatio)})
                </Text>
                {isActive && (
                  <Text style={[typography.caption2, { color: colors.textSecondary }]}>
                    {formatThroughput(progress.throughputMbps)} · {formatEta(progress.etaSeconds)}
                  </Text>
                )}
              </View>
            </View>
          ) : null}

          {/* Actions */}
          {(isActive || isPaused) && onAction ? (
            <View style={styles.actions}>
              {isActive && (
                <Pressable onPress={() => handleAction('pause')} hitSlop={layout.hitSlop}>
                  <Feather name="pause" size={18} color={colors.textSecondary} />
                </Pressable>
              )}
              {isPaused && (
                <Pressable onPress={() => handleAction('resume')} hitSlop={layout.hitSlop}>
                  <Feather name="play" size={18} color={colors.primary} />
                </Pressable>
              )}
              <Pressable onPress={() => handleAction('cancel')} hitSlop={layout.hitSlop}>
                <Feather name="x" size={18} color={colors.error} />
              </Pressable>
            </View>
          ) : null}
        </View>
      </Pressable>
    );
  },
  (prev, next) =>
    prev.session.id === next.session.id &&
    prev.session.progress.state === next.session.progress.state &&
    prev.session.progress.bytesTransferred === next.session.progress.bytesTransferred,
);

const styles = StyleSheet.create({
  container: {
    flexDirection: 'row',
    alignItems: 'flex-start',
    padding: spacing.base,
    borderRadius: radius.lg,
    borderWidth: 1,
    marginHorizontal: spacing.base,
    marginBottom: spacing.sm,
  },
  iconWrap: {
    width: 44,
    height: 44,
    borderRadius: 22,
    alignItems: 'center',
    justifyContent: 'center',
  },
  content: {
    flex: 1,
    marginLeft: spacing.md,
  },
  header: {
    flexDirection: 'row',
    alignItems: 'center',
  },
  progressRow: {
    marginTop: spacing.sm,
    gap: spacing.xs,
  },
  statsRow: {
    flexDirection: 'row',
    justifyContent: 'space-between',
  },
  actions: {
    flexDirection: 'row',
    gap: spacing.base,
    marginTop: spacing.sm,
    justifyContent: 'flex-end',
  },
});

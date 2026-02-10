// ─── Transfer Detail Screen ────────────────────────────────────
// Shows detailed progress and stats for a single transfer

import React, { useCallback, useEffect, useMemo } from 'react';
import { View, Text, ScrollView, StyleSheet, Alert } from 'react-native';
import { useLocalSearchParams, useRouter } from 'expo-router';
import { Feather } from '@expo/vector-icons';
import { useTransferStore } from '@/store/useTransferStore';
import { useThemeColors } from '@/hooks/useThemeColors';
import { ProgressBar } from '@/components/ProgressBar';
import { Button } from '@/components/Button';
import { spacing, typography, radius, shadows } from '@/theme';
import {
  formatBytes,
  formatThroughput,
  formatEta,
  formatPercent,
  formatDuration,
} from '@/utils/format';

// ─── Stat Row ──────────────────────────────────────────────────

function StatRow({
  label,
  value,
  colors,
}: {
  label: string;
  value: string;
  colors: ReturnType<typeof useThemeColors>;
}) {
  return (
    <View style={statStyles.row}>
      <Text style={[typography.subhead, { color: colors.textSecondary }]}>{label}</Text>
      <Text style={[typography.headline, { color: colors.text }]}>{value}</Text>
    </View>
  );
}

const statStyles = StyleSheet.create({
  row: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    paddingVertical: spacing.sm,
  },
});

// ─── Screen ────────────────────────────────────────────────────

export default function TransferDetailScreen() {
  const { id } = useLocalSearchParams<{ id: string }>();
  const router = useRouter();
  const colors = useThemeColors();

  const activeTransfers = useTransferStore((s) => s.activeTransfers);
  const history = useTransferStore((s) => s.history);
  const pauseTransfer = useTransferStore((s) => s.pauseTransfer);
  const resumeTransfer = useTransferStore((s) => s.resumeTransfer);
  const cancelTransfer = useTransferStore((s) => s.cancelTransfer);

  const session = useMemo(
    () =>
      activeTransfers.find((t) => t.id === id) ??
      history.find((t) => t.id === id),
    [activeTransfers, history, id],
  );

  if (!session) {
    return (
      <View style={[styles.container, { backgroundColor: colors.background }]}>
        <Text style={[typography.body, { color: colors.textSecondary, textAlign: 'center' }]}>
          Transfer not found
        </Text>
      </View>
    );
  }

  const { progress, peerDevice, direction, stats } = session;
  const progressRatio =
    progress.totalBytes > 0 ? progress.bytesTransferred / progress.totalBytes : 0;

  const isActive = ['in_progress', 'preparing', 'resuming'].includes(progress.state);
  const isPaused = progress.state === 'paused';
  const isTerminal = ['completed', 'failed', 'cancelled'].includes(progress.state);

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

  const handlePause = useCallback(() => pauseTransfer(session.id), [session.id, pauseTransfer]);
  const handleResume = useCallback(() => resumeTransfer(session.id), [session.id, resumeTransfer]);
  const handleCancel = useCallback(() => {
    Alert.alert('Cancel Transfer', 'Are you sure?', [
      { text: 'No', style: 'cancel' },
      { text: 'Cancel Transfer', style: 'destructive', onPress: () => cancelTransfer(session.id) },
    ]);
  }, [session.id, cancelTransfer]);

  return (
    <ScrollView
      style={[styles.container, { backgroundColor: colors.background }]}
      contentContainerStyle={styles.content}
      showsVerticalScrollIndicator={false}
    >
      {/* Header */}
      <View style={styles.headerCenter}>
        <View style={[styles.bigIcon, { backgroundColor: stateColor + '18' }]}>
          <Feather
            name={direction === 'send' ? 'arrow-up-circle' : 'arrow-down-circle'}
            size={48}
            color={stateColor}
          />
        </View>
        <Text style={[typography.title2, { color: colors.text, marginTop: spacing.md }]}>
          {direction === 'send' ? 'Sending to' : 'Receiving from'}
        </Text>
        <Text style={[typography.title3, { color: colors.primary }]}>
          {peerDevice.deviceName}
        </Text>
      </View>

      {/* Progress */}
      <View style={[styles.card, { backgroundColor: colors.card, borderColor: colors.borderSubtle }]}>
        <View style={styles.progressHeader}>
          <Text style={[typography.headline, { color: colors.text }]}>
            {formatPercent(progressRatio)}
          </Text>
          <Text style={[typography.subhead, { color: stateColor, textTransform: 'capitalize' }]}>
            {progress.state.replace('_', ' ')}
          </Text>
        </View>
        <ProgressBar progress={progressRatio} height={8} fillColor={stateColor} />

        <View style={styles.statsGrid}>
          <StatRow
            label="Transferred"
            value={`${formatBytes(progress.bytesTransferred)} / ${formatBytes(progress.totalBytes)}`}
            colors={colors}
          />
          <StatRow
            label="Files"
            value={`${progress.filesTransferred} / ${progress.totalFiles}`}
            colors={colors}
          />
          {isActive && (
            <>
              <StatRow
                label="Speed"
                value={formatThroughput(progress.throughputMbps)}
                colors={colors}
              />
              <StatRow label="ETA" value={formatEta(progress.etaSeconds)} colors={colors} />
            </>
          )}
          {progress.currentFile ? (
            <StatRow label="Current File" value={progress.currentFile} colors={colors} />
          ) : null}
        </View>
      </View>

      {/* Completed stats */}
      {isTerminal && stats ? (
        <View style={[styles.card, { backgroundColor: colors.card, borderColor: colors.borderSubtle }]}>
          <Text style={[typography.headline, { color: colors.text, marginBottom: spacing.sm }]}>
            Statistics
          </Text>
          <StatRow
            label="Duration"
            value={formatDuration(stats.durationMs)}
            colors={colors}
          />
          <StatRow
            label="Avg Throughput"
            value={formatThroughput(stats.throughputMbps)}
            colors={colors}
          />
          <StatRow label="RTT (p50)" value={`${stats.rttP50Ms.toFixed(1)} ms`} colors={colors} />
          <StatRow label="RTT (p99)" value={`${stats.rttP99Ms.toFixed(1)} ms`} colors={colors} />
          <StatRow
            label="Packet Loss"
            value={`${stats.lossPercent.toFixed(2)}%`}
            colors={colors}
          />
          <StatRow
            label="Active Streams"
            value={String(stats.activeStreams)}
            colors={colors}
          />
        </View>
      ) : null}

      {/* Actions */}
      {!isTerminal && (
        <View style={styles.actions}>
          {isActive && (
            <Button title="Pause" onPress={handlePause} variant="secondary" fullWidth />
          )}
          {isPaused && (
            <Button title="Resume" onPress={handleResume} variant="primary" fullWidth />
          )}
          <Button title="Cancel Transfer" onPress={handleCancel} variant="danger" fullWidth />
        </View>
      )}
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
  },
  content: {
    padding: spacing.base,
    gap: spacing.lg,
    paddingBottom: spacing['4xl'],
  },
  headerCenter: {
    alignItems: 'center',
    paddingVertical: spacing.lg,
  },
  bigIcon: {
    width: 88,
    height: 88,
    borderRadius: 44,
    alignItems: 'center',
    justifyContent: 'center',
  },
  card: {
    borderRadius: radius.lg,
    borderWidth: 1,
    padding: spacing.base,
  },
  progressHeader: {
    flexDirection: 'row',
    justifyContent: 'space-between',
    alignItems: 'center',
    marginBottom: spacing.sm,
  },
  statsGrid: {
    marginTop: spacing.md,
  },
  actions: {
    gap: spacing.sm,
    marginTop: spacing.sm,
  },
});

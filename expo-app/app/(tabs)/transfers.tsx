// ─── Transfers Screen ──────────────────────────────────────────
// Active transfers + paginated history with optimized FlatList

import React, { useCallback, useEffect, useMemo } from 'react';
import {
  View,
  Text,
  SectionList,
  RefreshControl,
  StyleSheet,
  ActivityIndicator,
  type SectionListRenderItemInfo,
} from 'react-native';
import { useRouter } from 'expo-router';
import { useTransferStore } from '@/store/useTransferStore';
import { useThemeColors } from '@/hooks/useThemeColors';
import { TransferItem } from '@/components/TransferItem';
import { EmptyState } from '@/components/EmptyState';
import { spacing, typography } from '@/theme';
import type { TransferSession } from '@/types';

// ─── Stable key extractor ──────────────────────────────────────
const keyExtractor = (item: TransferSession) => item.id;

interface Section {
  title: string;
  data: TransferSession[];
}

export default function TransfersScreen() {
  const router = useRouter();
  const colors = useThemeColors();

  const activeTransfers = useTransferStore((s) => s.activeTransfers);
  const history = useTransferStore((s) => s.history);
  const isLoading = useTransferStore((s) => s.isLoading);
  const historyHasMore = useTransferStore((s) => s.historyHasMore);
  const loadActiveTransfers = useTransferStore((s) => s.loadActiveTransfers);
  const loadHistory = useTransferStore((s) => s.loadHistory);
  const loadMoreHistory = useTransferStore((s) => s.loadMoreHistory);
  const pauseTransfer = useTransferStore((s) => s.pauseTransfer);
  const resumeTransfer = useTransferStore((s) => s.resumeTransfer);
  const cancelTransfer = useTransferStore((s) => s.cancelTransfer);

  useEffect(() => {
    loadActiveTransfers();
    loadHistory(true);
  }, [loadActiveTransfers, loadHistory]);

  // ─── Sections ────────────────────────────────────────────────

  const sections: Section[] = useMemo(() => {
    const result: Section[] = [];
    if (activeTransfers.length > 0) {
      result.push({ title: 'Active', data: activeTransfers });
    }
    if (history.length > 0) {
      result.push({ title: 'History', data: history });
    }
    return result;
  }, [activeTransfers, history]);

  // ─── Handlers ────────────────────────────────────────────────

  const handlePress = useCallback(
    (session: TransferSession) => {
      router.push({ pathname: '/transfer-detail', params: { id: session.id } });
    },
    [router],
  );

  const handleAction = useCallback(
    (session: TransferSession, action: 'pause' | 'resume' | 'cancel') => {
      switch (action) {
        case 'pause':
          pauseTransfer(session.id);
          break;
        case 'resume':
          resumeTransfer(session.id);
          break;
        case 'cancel':
          cancelTransfer(session.id);
          break;
      }
    },
    [pauseTransfer, resumeTransfer, cancelTransfer],
  );

  const handleRefresh = useCallback(async () => {
    await Promise.all([loadActiveTransfers(), loadHistory(true)]);
  }, [loadActiveTransfers, loadHistory]);

  // ─── Render item ─────────────────────────────────────────────

  const renderItem = useCallback(
    ({ item }: SectionListRenderItemInfo<TransferSession, Section>) => (
      <TransferItem session={item} onPress={handlePress} onAction={handleAction} />
    ),
    [handlePress, handleAction],
  );

  // ─── Section header ─────────────────────────────────────────

  const renderSectionHeader = useCallback(
    ({ section }: { section: Section }) => (
      <View style={[styles.sectionHeader, { backgroundColor: colors.background }]}>
        <Text style={[typography.title3, { color: colors.text }]}>{section.title}</Text>
        {section.title === 'Active' && (
          <View style={[styles.countBadge, { backgroundColor: colors.primary }]}>
            <Text style={[typography.caption2, { color: colors.primaryText }]}>
              {section.data.length}
            </Text>
          </View>
        )}
      </View>
    ),
    [colors],
  );

  // ─── Footer (load more) ─────────────────────────────────────

  const renderFooter = useCallback(() => {
    if (!historyHasMore) return null;
    return (
      <View style={styles.footer}>
        <ActivityIndicator size="small" color={colors.primary} />
      </View>
    );
  }, [historyHasMore, colors]);

  // ─── Empty ───────────────────────────────────────────────────

  if (!isLoading && activeTransfers.length === 0 && history.length === 0) {
    return (
      <View style={[styles.container, { backgroundColor: colors.background }]}>
        <EmptyState
          icon="repeat"
          title="No Transfers Yet"
          subtitle="Select a device from Discover to send files, or wait for incoming transfers."
        />
      </View>
    );
  }

  return (
    <View style={[styles.container, { backgroundColor: colors.background }]}>
      <View style={styles.titleRow}>
        <Text style={[typography.largeTitle, { color: colors.text }]}>Transfers</Text>
      </View>
      <SectionList<TransferSession, Section>
        sections={sections}
        renderItem={renderItem}
        renderSectionHeader={renderSectionHeader}
        keyExtractor={keyExtractor}
        ListFooterComponent={renderFooter}
        onEndReached={loadMoreHistory}
        onEndReachedThreshold={0.3}
        windowSize={11}
        maxToRenderPerBatch={8}
        initialNumToRender={10}
        removeClippedSubviews
        stickySectionHeadersEnabled
        refreshControl={
          <RefreshControl
            refreshing={isLoading}
            onRefresh={handleRefresh}
            tintColor={colors.primary}
          />
        }
        showsVerticalScrollIndicator={false}
      />
    </View>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
  },
  titleRow: {
    paddingHorizontal: spacing.base,
    paddingTop: spacing.xl,
    paddingBottom: spacing.sm,
  },
  sectionHeader: {
    flexDirection: 'row',
    alignItems: 'center',
    gap: spacing.sm,
    paddingHorizontal: spacing.base,
    paddingVertical: spacing.sm,
  },
  countBadge: {
    paddingHorizontal: 8,
    paddingVertical: 2,
    borderRadius: 10,
  },
  footer: {
    padding: spacing.lg,
    alignItems: 'center',
  },
});

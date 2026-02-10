// ─── Settings Screen ───────────────────────────────────────────

import React, { useCallback, useMemo } from 'react';
import { View, Text, ScrollView, Switch, StyleSheet, Alert } from 'react-native';
import { Feather } from '@expo/vector-icons';
import * as Device from 'expo-device';
import { useSettingsStore } from '@/store/useSettingsStore';
import { useAuthStore } from '@/store/useAuthStore';
import { useThemeColors } from '@/hooks/useThemeColors';
import { Button } from '@/components/Button';
import { spacing, typography, radius } from '@/theme';

// ─── Section Row Component ─────────────────────────────────────

interface RowProps {
  icon: keyof typeof Feather.glyphMap;
  label: string;
  value?: string;
  trailing?: React.ReactNode;
}

function SettingRow({ icon, label, value, trailing }: RowProps) {
  const colors = useThemeColors();
  return (
    <View style={[styles.row, { borderBottomColor: colors.borderSubtle }]}>
      <Feather name={icon} size={20} color={colors.icon} />
      <Text style={[typography.body, { color: colors.text, flex: 1, marginLeft: spacing.md }]}>
        {label}
      </Text>
      {value ? (
        <Text style={[typography.subhead, { color: colors.textSecondary }]}>{value}</Text>
      ) : null}
      {trailing}
    </View>
  );
}

// ─── Settings Screen ───────────────────────────────────────────

export default function SettingsScreen() {
  const colors = useThemeColors();
  const settings = useSettingsStore();
  const profile = useAuthStore((s) => s.profile);
  const logout = useAuthStore((s) => s.logout);

  const handleThemeChange = useCallback(() => {
    let next: 'light' | 'dark' | 'system';
    if (settings.theme === 'system') {
      next = 'light';
    } else if (settings.theme === 'light') {
      next = 'dark';
    } else {
      next = 'system';
    }
    settings.update({ theme: next });
  }, [settings]);

  const handleLogout = useCallback(() => {
    Alert.alert('Sign Out', 'Are you sure you want to sign out?', [
      { text: 'Cancel', style: 'cancel' },
      { text: 'Sign Out', style: 'destructive', onPress: logout },
    ]);
  }, [logout]);

  const themeLabel = useMemo(
    () => ({ system: 'System', light: 'Light', dark: 'Dark' })[settings.theme],
    [settings.theme],
  );

  return (
    <ScrollView
      style={[styles.container, { backgroundColor: colors.background }]}
      contentContainerStyle={styles.content}
      showsVerticalScrollIndicator={false}
    >
      <Text style={[typography.largeTitle, { color: colors.text }]}>Settings</Text>

      {/* Device Info */}
      <View style={[styles.section, { backgroundColor: colors.card, borderColor: colors.borderSubtle }]}>
        <Text style={[typography.caption1, styles.sectionTitle, { color: colors.textSecondary }]}>
          DEVICE
        </Text>
        <SettingRow
          icon="smartphone"
          label="Device Name"
          value={profile?.deviceName ?? Device.deviceName ?? 'Unknown'}
        />
        <SettingRow icon="hash" label="Device ID" value={profile?.deviceId ?? '—'} />
      </View>

      {/* Appearance */}
      <View style={[styles.section, { backgroundColor: colors.card, borderColor: colors.borderSubtle }]}>
        <Text style={[typography.caption1, styles.sectionTitle, { color: colors.textSecondary }]}>
          APPEARANCE
        </Text>
        <SettingRow
          icon="moon"
          label="Theme"
          trailing={
            <Button title={themeLabel} onPress={handleThemeChange} variant="secondary" size="sm" />
          }
        />
      </View>

      {/* Transfer */}
      <View style={[styles.section, { backgroundColor: colors.card, borderColor: colors.borderSubtle }]}>
        <Text style={[typography.caption1, styles.sectionTitle, { color: colors.textSecondary }]}>
          TRANSFERS
        </Text>
        <SettingRow
          icon="check-circle"
          label="Auto-accept from paired"
          trailing={
            <Switch
              value={settings.autoAcceptFromPaired}
              onValueChange={(v) => settings.update({ autoAcceptFromPaired: v })}
              trackColor={{ false: colors.progressTrack, true: colors.primary + '66' }}
              thumbColor={settings.autoAcceptFromPaired ? colors.primary : colors.textTertiary}
            />
          }
        />
        <SettingRow
          icon="bell"
          label="Transfer notifications"
          trailing={
            <Switch
              value={settings.showTransferNotifications}
              onValueChange={(v) => settings.update({ showTransferNotifications: v })}
              trackColor={{ false: colors.progressTrack, true: colors.primary + '66' }}
              thumbColor={settings.showTransferNotifications ? colors.primary : colors.textTertiary}
            />
          }
        />
        <SettingRow
          icon="layers"
          label="Parallel streams"
          value={String(settings.maxParallelStreams)}
        />
        <SettingRow
          icon="rotate-cw"
          label="Resume support"
          trailing={
            <Switch
              value={settings.enableResume}
              onValueChange={(v) => settings.update({ enableResume: v })}
              trackColor={{ false: colors.progressTrack, true: colors.primary + '66' }}
              thumbColor={settings.enableResume ? colors.primary : colors.textTertiary}
            />
          }
        />
      </View>

      {/* Network */}
      <View style={[styles.section, { backgroundColor: colors.card, borderColor: colors.borderSubtle }]}>
        <Text style={[typography.caption1, styles.sectionTitle, { color: colors.textSecondary }]}>
          NETWORK
        </Text>
        <SettingRow icon="zap" label="QUIC Port" value={String(settings.quicPort)} />
        <SettingRow icon="server" label="TCP Port" value={String(settings.tcpPort)} />
      </View>

      {/* Account */}
      <View style={styles.logoutSection}>
        <Button title="Sign Out" onPress={handleLogout} variant="danger" fullWidth />
      </View>

      {/* Version */}
      <Text style={[typography.caption2, { color: colors.textTertiary, textAlign: 'center' }]}>
        SwiftDrop v1.0.0 · Protocol v1
      </Text>
    </ScrollView>
  );
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
  },
  content: {
    paddingHorizontal: spacing.base,
    paddingTop: spacing.xl,
    paddingBottom: spacing['4xl'],
    gap: spacing.lg,
  },
  section: {
    borderRadius: radius.lg,
    borderWidth: 1,
    overflow: 'hidden',
  },
  sectionTitle: {
    paddingHorizontal: spacing.base,
    paddingTop: spacing.md,
    paddingBottom: spacing.xs,
    fontWeight: '600',
    letterSpacing: 0.5,
  },
  row: {
    flexDirection: 'row',
    alignItems: 'center',
    paddingVertical: spacing.md,
    paddingHorizontal: spacing.base,
    borderBottomWidth: StyleSheet.hairlineWidth,
    minHeight: 48,
  },
  logoutSection: {
    marginTop: spacing.sm,
  },
});

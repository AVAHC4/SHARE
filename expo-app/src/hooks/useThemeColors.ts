// ─── useThemeColors Hook ───────────────────────────────────────

import { useColorScheme } from 'react-native';
import { colors, type ThemeColors } from '@/theme';
import { useSettingsStore } from '@/store/useSettingsStore';

export function useThemeColors(): ThemeColors & { isDark: boolean } {
  const systemScheme = useColorScheme();
  const themePref = useSettingsStore((s) => s.theme);

  const isDark =
    themePref === 'system' ? systemScheme === 'dark' : themePref === 'dark';

  const themeColors = isDark ? colors.dark : colors.light;

  return { ...themeColors, isDark };
}

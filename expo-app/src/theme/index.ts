// ─── Theme ─────────────────────────────────────────────────────
// Design tokens for SwiftDrop mobile UI

import { Dimensions, Platform, PixelRatio } from 'react-native';

const { width: SCREEN_WIDTH, height: SCREEN_HEIGHT } = Dimensions.get('window');

// ─── Responsive scaling ────────────────────────────────────────

const BASE_WIDTH = 375; // iPhone SE logical width

/** Scale a value relative to the design base width */
export function scale(size: number): number {
  return Math.round(PixelRatio.roundToNearestPixel((SCREEN_WIDTH / BASE_WIDTH) * size));
}

/** Scale vertical values relative to screen height */
export function verticalScale(size: number): number {
  const BASE_HEIGHT = 812;
  return Math.round(PixelRatio.roundToNearestPixel((SCREEN_HEIGHT / BASE_HEIGHT) * size));
}

/** Moderate scale — for fonts (less aggressive) */
export function moderateScale(size: number, factor = 0.5): number {
  return Math.round(size + (scale(size) - size) * factor);
}

// ─── Color Palette ─────────────────────────────────────────────

const palette = {
  // Brand
  blue50: '#EFF6FF',
  blue100: '#DBEAFE',
  blue400: '#60A5FA',
  blue500: '#3B82F6',
  blue600: '#2563EB',
  blue700: '#1D4ED8',

  // Grays
  gray50: '#F9FAFB',
  gray100: '#F3F4F6',
  gray200: '#E5E7EB',
  gray300: '#D1D5DB',
  gray400: '#9CA3AF',
  gray500: '#6B7280',
  gray600: '#4B5563',
  gray700: '#374151',
  gray800: '#1F2937',
  gray900: '#111827',
  gray950: '#0A0A0F',

  // Semantic
  green400: '#4ADE80',
  green500: '#22C55E',
  green600: '#16A34A',
  red400: '#F87171',
  red500: '#EF4444',
  red600: '#DC2626',
  amber400: '#FBBF24',
  amber500: '#F59E0B',

  white: '#FFFFFF',
  black: '#000000',
  transparent: 'transparent',
} as const;

export const colors = {
  light: {
    background: palette.white,
    surface: palette.gray50,
    surfaceElevated: palette.white,
    border: palette.gray200,
    borderSubtle: palette.gray100,
    text: palette.gray900,
    textSecondary: palette.gray500,
    textTertiary: palette.gray400,
    primary: palette.blue600,
    primaryText: palette.white,
    success: palette.green600,
    error: palette.red500,
    warning: palette.amber500,
    icon: palette.gray500,
    iconActive: palette.blue600,
    overlay: 'rgba(0,0,0,0.4)',
    card: palette.white,
    cardShadow: 'rgba(0,0,0,0.08)',
    statusIdle: palette.green500,
    statusBusy: palette.amber500,
    statusReceiving: palette.blue500,
    progressTrack: palette.gray200,
    progressFill: palette.blue600,
    tabBar: palette.white,
    tabBarBorder: palette.gray200,
  },
  dark: {
    background: palette.gray950,
    surface: palette.gray900,
    surfaceElevated: palette.gray800,
    border: palette.gray700,
    borderSubtle: palette.gray800,
    text: palette.gray50,
    textSecondary: palette.gray400,
    textTertiary: palette.gray600,
    primary: palette.blue500,
    primaryText: palette.white,
    success: palette.green400,
    error: palette.red400,
    warning: palette.amber400,
    icon: palette.gray400,
    iconActive: palette.blue400,
    overlay: 'rgba(0,0,0,0.6)',
    card: palette.gray800,
    cardShadow: 'rgba(0,0,0,0.3)',
    statusIdle: palette.green400,
    statusBusy: palette.amber400,
    statusReceiving: palette.blue400,
    progressTrack: palette.gray700,
    progressFill: palette.blue500,
    tabBar: palette.gray900,
    tabBarBorder: palette.gray800,
  },
} as const;

export type ThemeColors = (typeof colors)['light'];

// ─── Typography ────────────────────────────────────────────────

export const typography = {
  largeTitle: {
    fontSize: moderateScale(34),
    fontWeight: '700' as const,
    lineHeight: moderateScale(41),
    letterSpacing: 0.37,
  },
  title1: {
    fontSize: moderateScale(28),
    fontWeight: '700' as const,
    lineHeight: moderateScale(34),
    letterSpacing: 0.36,
  },
  title2: {
    fontSize: moderateScale(22),
    fontWeight: '700' as const,
    lineHeight: moderateScale(28),
    letterSpacing: 0.35,
  },
  title3: {
    fontSize: moderateScale(20),
    fontWeight: '600' as const,
    lineHeight: moderateScale(25),
    letterSpacing: 0.38,
  },
  headline: {
    fontSize: moderateScale(17),
    fontWeight: '600' as const,
    lineHeight: moderateScale(22),
    letterSpacing: -0.41,
  },
  body: {
    fontSize: moderateScale(17),
    fontWeight: '400' as const,
    lineHeight: moderateScale(22),
    letterSpacing: -0.41,
  },
  callout: {
    fontSize: moderateScale(16),
    fontWeight: '400' as const,
    lineHeight: moderateScale(21),
    letterSpacing: -0.32,
  },
  subhead: {
    fontSize: moderateScale(15),
    fontWeight: '400' as const,
    lineHeight: moderateScale(20),
    letterSpacing: -0.24,
  },
  footnote: {
    fontSize: moderateScale(13),
    fontWeight: '400' as const,
    lineHeight: moderateScale(18),
    letterSpacing: -0.08,
  },
  caption1: {
    fontSize: moderateScale(12),
    fontWeight: '400' as const,
    lineHeight: moderateScale(16),
    letterSpacing: 0,
  },
  caption2: {
    fontSize: moderateScale(11),
    fontWeight: '400' as const,
    lineHeight: moderateScale(13),
    letterSpacing: 0.07,
  },
} as const;

// ─── Spacing ───────────────────────────────────────────────────

export const spacing = {
  xs: scale(4),
  sm: scale(8),
  md: scale(12),
  base: scale(16),
  lg: scale(20),
  xl: scale(24),
  '2xl': scale(32),
  '3xl': scale(40),
  '4xl': scale(48),
  '5xl': scale(64),
} as const;

// ─── Radius ────────────────────────────────────────────────────

export const radius = {
  sm: scale(6),
  md: scale(10),
  lg: scale(14),
  xl: scale(20),
  full: 9999,
} as const;

// ─── Shadows ───────────────────────────────────────────────────

export const shadows = {
  sm: Platform.select({
    ios: {
      shadowColor: '#000',
      shadowOffset: { width: 0, height: 1 },
      shadowOpacity: 0.06,
      shadowRadius: 2,
    },
    android: { elevation: 1 },
    default: {},
  }),
  md: Platform.select({
    ios: {
      shadowColor: '#000',
      shadowOffset: { width: 0, height: 2 },
      shadowOpacity: 0.1,
      shadowRadius: 4,
    },
    android: { elevation: 3 },
    default: {},
  }),
  lg: Platform.select({
    ios: {
      shadowColor: '#000',
      shadowOffset: { width: 0, height: 4 },
      shadowOpacity: 0.15,
      shadowRadius: 12,
    },
    android: { elevation: 6 },
    default: {},
  }),
} as const;

// ─── Animation ─────────────────────────────────────────────────

export const animation = {
  fast: 150,
  normal: 250,
  slow: 400,
  spring: { damping: 15, stiffness: 150, mass: 1 },
} as const;

// ─── Layout ────────────────────────────────────────────────────

export const layout = {
  screenWidth: SCREEN_WIDTH,
  screenHeight: SCREEN_HEIGHT,
  isSmallDevice: SCREEN_WIDTH < 375,
  hitSlop: { top: 12, bottom: 12, left: 12, right: 12 },
} as const;

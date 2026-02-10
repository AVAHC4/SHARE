// ─── Button Component ──────────────────────────────────────────
// Pressable with haptic feedback, loading state, and variants

import React, { memo, useCallback } from 'react';
import {
  Pressable,
  Text,
  StyleSheet,
  ActivityIndicator,
  type ViewStyle,
  type TextStyle,
} from 'react-native';
import * as Haptics from 'expo-haptics';
import { useThemeColors } from '@/hooks/useThemeColors';
import { spacing, radius, typography, layout } from '@/theme';

type ButtonVariant = 'primary' | 'secondary' | 'outline' | 'ghost' | 'danger';
type ButtonSize = 'sm' | 'md' | 'lg';

interface ButtonProps {
  title: string;
  onPress: () => void;
  variant?: ButtonVariant;
  size?: ButtonSize;
  isLoading?: boolean;
  disabled?: boolean;
  icon?: React.ReactNode;
  fullWidth?: boolean;
  style?: ViewStyle;
  textStyle?: TextStyle;
}

export const Button = memo(function Button({
  title,
  onPress,
  variant = 'primary',
  size = 'md',
  isLoading = false,
  disabled = false,
  icon,
  fullWidth = false,
  style,
  textStyle,
}: ButtonProps) {
  const colors = useThemeColors();

  const handlePress = useCallback(() => {
    if (disabled || isLoading) return;
    Haptics.impactAsync(Haptics.ImpactFeedbackStyle.Light);
    onPress();
  }, [disabled, isLoading, onPress]);

  const buttonColors = {
    primary: {
      bg: colors.primary,
      bgPressed: colors.primary + 'CC',
      text: colors.primaryText,
      border: 'transparent',
    },
    secondary: {
      bg: colors.surface,
      bgPressed: colors.border,
      text: colors.text,
      border: colors.border,
    },
    outline: {
      bg: 'transparent',
      bgPressed: colors.surface,
      text: colors.primary,
      border: colors.primary,
    },
    ghost: {
      bg: 'transparent',
      bgPressed: colors.surface,
      text: colors.text,
      border: 'transparent',
    },
    danger: {
      bg: colors.error,
      bgPressed: colors.error + 'CC',
      text: '#FFFFFF',
      border: 'transparent',
    },
  }[variant];

  const sizeStyles = {
    sm: { paddingVertical: spacing.xs, paddingHorizontal: spacing.md, ...typography.footnote },
    md: { paddingVertical: spacing.sm, paddingHorizontal: spacing.base, ...typography.callout },
    lg: { paddingVertical: spacing.md, paddingHorizontal: spacing.xl, ...typography.headline },
  }[size];

  return (
    <Pressable
      onPress={handlePress}
      disabled={disabled || isLoading}
      hitSlop={layout.hitSlop}
      style={({ pressed }) => [
        styles.base,
        {
          backgroundColor: pressed ? buttonColors.bgPressed : buttonColors.bg,
          borderColor: buttonColors.border,
          borderWidth: variant === 'outline' || variant === 'secondary' ? 1 : 0,
          paddingVertical: sizeStyles.paddingVertical,
          paddingHorizontal: sizeStyles.paddingHorizontal,
          opacity: disabled ? 0.5 : 1,
        },
        fullWidth && styles.fullWidth,
        style,
      ]}
    >
      {isLoading ? (
        <ActivityIndicator size="small" color={buttonColors.text} />
      ) : (
        <>
          {icon}
          <Text
            style={[
              styles.text,
              {
                color: buttonColors.text,
                fontSize: sizeStyles.fontSize,
                fontWeight: sizeStyles.fontWeight,
                marginLeft: icon ? spacing.sm : 0,
              },
              textStyle,
            ]}
          >
            {title}
          </Text>
        </>
      )}
    </Pressable>
  );
});

const styles = StyleSheet.create({
  base: {
    flexDirection: 'row',
    alignItems: 'center',
    justifyContent: 'center',
    borderRadius: radius.md,
    minHeight: 44, // Accessibility minimum
  },
  fullWidth: {
    width: '100%',
  },
  text: {
    textAlign: 'center',
  },
});

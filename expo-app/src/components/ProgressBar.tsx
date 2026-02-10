// ─── ProgressBar Component ─────────────────────────────────────

import React, { memo, useEffect } from 'react';
import { View, StyleSheet } from 'react-native';
import Animated, {
  useSharedValue,
  useAnimatedStyle,
  withTiming,
  Easing,
} from 'react-native-reanimated';
import { useThemeColors } from '@/hooks/useThemeColors';
import { radius } from '@/theme';

interface ProgressBarProps {
  /** Progress ratio 0–1 */
  progress: number;
  /** Height in px */
  height?: number;
  /** Whether to animate changes */
  animated?: boolean;
  /** Override track color */
  trackColor?: string;
  /** Override fill color */
  fillColor?: string;
}

export const ProgressBar = memo(function ProgressBar({
  progress,
  height = 6,
  animated = true,
  trackColor,
  fillColor,
}: ProgressBarProps) {
  const colors = useThemeColors();
  const animatedProgress = useSharedValue(0);

  useEffect(() => {
    const clamped = Math.min(1, Math.max(0, progress));
    if (animated) {
      animatedProgress.value = withTiming(clamped, {
        duration: 300,
        easing: Easing.out(Easing.cubic),
      });
    } else {
      animatedProgress.value = clamped;
    }
  }, [progress, animated, animatedProgress]);

  const fillStyle = useAnimatedStyle(() => ({
    width: `${animatedProgress.value * 100}%`,
  }));

  return (
    <View
      style={[
        styles.track,
        {
          height,
          backgroundColor: trackColor ?? colors.progressTrack,
          borderRadius: height / 2,
        },
      ]}
    >
      <Animated.View
        style={[
          styles.fill,
          fillStyle,
          {
            backgroundColor: fillColor ?? colors.progressFill,
            borderRadius: height / 2,
          },
        ]}
      />
    </View>
  );
});

const styles = StyleSheet.create({
  track: {
    width: '100%',
    overflow: 'hidden',
  },
  fill: {
    height: '100%',
  },
});

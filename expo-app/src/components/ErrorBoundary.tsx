// ─── ErrorBoundary Component ───────────────────────────────────

import React, { Component, type ErrorInfo, type ReactNode } from 'react';
import { View, Text, StyleSheet } from 'react-native';
import * as Sentry from '@sentry/react-native';
import { Button } from './Button';
import { spacing, typography } from '@/theme';

interface Props {
  children: ReactNode;
  fallback?: ReactNode;
}

interface State {
  hasError: boolean;
  error: Error | null;
}

export class ErrorBoundary extends Component<Props, State> {
  state: State = { hasError: false, error: null };

  static getDerivedStateFromError(error: Error): State {
    return { hasError: true, error };
  }

  componentDidCatch(error: Error, errorInfo: ErrorInfo) {
    Sentry.captureException(error, { extra: { componentStack: errorInfo.componentStack } });
  }

  handleRetry = () => {
    this.setState({ hasError: false, error: null });
  };

  render() {
    if (this.state.hasError) {
      if (this.props.fallback) return this.props.fallback;

      return (
        <View style={styles.container}>
          <Text style={[typography.title2, styles.title]}>Something went wrong</Text>
          <Text style={[typography.subhead, styles.message]}>
            {this.state.error?.message ?? 'An unexpected error occurred'}
          </Text>
          <Button title="Try Again" onPress={this.handleRetry} variant="primary" />
        </View>
      );
    }

    return this.props.children;
  }
}

const styles = StyleSheet.create({
  container: {
    flex: 1,
    alignItems: 'center',
    justifyContent: 'center',
    padding: spacing['2xl'],
  },
  title: {
    color: '#EF4444',
    marginBottom: spacing.sm,
  },
  message: {
    color: '#6B7280',
    textAlign: 'center',
    marginBottom: spacing.xl,
  },
});

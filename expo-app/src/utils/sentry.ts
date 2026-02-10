// ─── Sentry Configuration ──────────────────────────────────────
// Extended configuration for performance monitoring

import * as Sentry from '@sentry/react-native';

/**
 * Configure Sentry performance monitoring and crash tracking.
 * Called from the root layout after Sentry.init().
 */
export function configureSentryPerformance() {
  // Automatic navigation breadcrumbs are handled by Sentry.wrap()

  // Add global scope tags
  Sentry.setTag('app', 'swiftdrop-mobile');
  Sentry.setTag('platform', 'expo');

  // Configure user context after auth
  return {
    setUser: (userId: string, deviceName: string) => {
      Sentry.setUser({
        id: userId,
        username: deviceName,
      });
    },
    clearUser: () => {
      Sentry.setUser(null);
    },
    trackTransfer: (transferId: string, direction: 'send' | 'receive') => {
      return Sentry.startSpan(
        {
          name: `transfer.${direction}`,
          op: 'transfer',
          attributes: { transferId },
        },
        (span) => span,
      );
    },
    captureTransferError: (error: Error, transferId: string) => {
      Sentry.captureException(error, {
        tags: { transferId },
        level: 'error',
      });
    },
  };
}

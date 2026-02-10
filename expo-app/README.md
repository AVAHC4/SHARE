# SwiftDrop — Expo Mobile App

Cross-platform mobile client for SwiftDrop built with **Expo SDK 52**, **TypeScript**, and **React Native**.

## Architecture

```
expo-app/
├── app/                    # Expo Router screens (file-based routing)
│   ├── _layout.tsx         # Root layout: Sentry, auth init, navigation shell
│   ├── index.tsx           # Redirect to discover tab
│   ├── pairing.tsx         # QR scanner modal for device pairing
│   ├── transfer-detail.tsx # Transfer progress + stats detail page
│   └── (tabs)/
│       ├── _layout.tsx     # Tab bar configuration
│       ├── discover.tsx    # Nearby device discovery + file picking
│       ├── transfers.tsx   # Active + historical transfers (SectionList)
│       └── settings.tsx    # App settings with persistence
├── src/
│   ├── api/                # REST API layer with retry, token refresh, pagination
│   │   ├── client.ts       # Central HTTP client with interceptors
│   │   ├── auth.ts         # JWT auth + SecureStore token persistence
│   │   ├── discovery.ts    # Device discovery endpoints
│   │   └── transfer.ts     # Transfer lifecycle endpoints
│   ├── store/              # Zustand state management
│   │   ├── useAuthStore.ts
│   │   ├── useDeviceStore.ts
│   │   ├── useTransferStore.ts
│   │   └── useSettingsStore.ts
│   ├── hooks/              # Custom React hooks
│   │   ├── useApi.ts           # Generic async API hook with loading/error
│   │   ├── usePaginatedList.ts # Infinite scroll / paginated fetch
│   │   ├── useNetworkStatus.ts # Wi-Fi / connectivity monitoring
│   │   └── useThemeColors.ts   # Dark/light mode color resolution
│   ├── components/         # Reusable UI components (all memoized)
│   │   ├── Button.tsx          # Pressable with variants, haptics, loading
│   │   ├── ProgressBar.tsx     # Animated progress bar (Reanimated)
│   │   ├── DeviceCard.tsx      # Device row with avatar, status, capabilities
│   │   ├── TransferItem.tsx    # Transfer row with progress, stats, actions
│   │   ├── QRScanner.tsx       # Camera-based QR scanner with permissions
│   │   ├── EmptyState.tsx      # Centered empty state with icon + CTA
│   │   ├── ErrorBoundary.tsx   # Class component error boundary → Sentry
│   │   ├── LoadingOverlay.tsx  # Full-screen or inline loading indicator
│   │   └── NetworkBanner.tsx   # Offline / no-WiFi warning banner
│   ├── theme/              # Design tokens: colors, typography, spacing
│   ├── types/              # TypeScript interfaces mirroring Rust core types
│   └── utils/
│       ├── format.ts       # Bytes, throughput, ETA, filename formatters
│       ├── retry.ts        # Exponential backoff with jitter, CancelToken
│       └── sentry.ts       # Sentry performance helpers
├── app.json                # Expo config: permissions, plugins, scheme
├── eas.json                # EAS Build profiles: dev, preview, production
├── tsconfig.json           # Strict TS with path aliases
└── package.json
```

## Key Decisions

| Area | Choice | Rationale |
|------|--------|-----------|
| **Framework** | Expo SDK 52 + Router | File-based routing, managed native modules, EAS CLI |
| **Language** | TypeScript (strict) | Type safety across API boundaries |
| **State** | Zustand | Minimal boilerplate, selective re-renders via selectors |
| **Auth** | JWT + expo-secure-store | Encrypted keychain storage on both platforms |
| **Styling** | StyleSheet + design tokens | No runtime CSS-in-JS overhead |
| **Animation** | react-native-reanimated | UI-thread animations for progress bars |
| **API** | Custom fetch client | Retry with backoff, automatic token refresh, pagination |
| **Crashes** | Sentry | Source maps via EAS, performance tracing |
| **Settings** | react-native-mmkv | Synchronous, fast KV store |

## Performance Optimizations

- **FlatList tuning**: `keyExtractor`, `getItemLayout`, `windowSize=11`, `maxToRenderPerBatch=10`, `removeClippedSubviews`
- **Memoization**: All list items wrapped in `React.memo()` with custom equality checks comparing only used fields
- **Stable callbacks**: `useCallback` for all handlers passed to child components
- **Selector pattern**: Zustand selectors extract only needed state slices, avoiding full-store re-renders
- **Responsive scaling**: `moderateScale()` for fonts, `scale()` for spacing — adapts across screen sizes

## Quick Start

```bash
cd expo-app
npm install
npx expo start
```

### EAS Build

```bash
# Preview APK
eas build --profile preview --platform android

# Production
eas build --profile production --platform all
```

## Environment Variables

| Variable | Description |
|----------|-------------|
| `EXPO_PUBLIC_API_BASE_URL` | Backend API base URL |
| `EXPO_PUBLIC_SENTRY_DSN` | Sentry DSN for crash reporting |

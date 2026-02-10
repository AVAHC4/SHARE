// ─── Domain Types ─────────────────────────────────────────────
// Mirrors the Rust core types for the mobile client

/** 8-char hex device identifier */
export type DeviceId = string;

export enum DeviceStatus {
  Idle = 'idle',
  Busy = 'busy',
  Receiving = 'receiving',
}

export interface DeviceInfo {
  deviceId: DeviceId;
  deviceName: string;
  addresses: string[];
  quicPort: number;
  tcpPort: number;
  capabilities: string[];
  status: DeviceStatus;
  isHotspot: boolean;
  /** Relative signal quality derived from mDNS TTL or RSSI */
  signalQuality?: NetworkQuality;
  /** Timestamp of last discovery or heartbeat */
  lastSeen: number;
}

export enum SessionState {
  Disconnected = 'disconnected',
  Discovering = 'discovering',
  Pairing = 'pairing',
  Connected = 'connected',
  Transferring = 'transferring',
  Completed = 'completed',
  Error = 'error',
}

export enum TransferDirection {
  Send = 'send',
  Receive = 'receive',
}

export enum TransferState {
  Preparing = 'preparing',
  InProgress = 'in_progress',
  Paused = 'paused',
  Resuming = 'resuming',
  Verifying = 'verifying',
  Completed = 'completed',
  Failed = 'failed',
  Cancelled = 'cancelled',
}

/** String union for loose comparison in components */
export type TransferStateValue = `${TransferState}`;

export enum NetworkQuality {
  Excellent = 'excellent',
  Good = 'good',
  Fair = 'fair',
  Poor = 'poor',
}

export interface QrPairingData {
  v: number;
  pk: string;
  pin: string;
  ip4: string;
  ip6?: string;
  qp: number;
  tp: number;
  id: string;
  name: string;
}

export interface FileEntryMeta {
  relativePath: string;
  fileType: 'file' | 'directory' | 'symlink';
  size: number;
  mtimeMs: number;
  permissions: number;
  chunkSize: number;
  chunkCount: number;
  blake3Hash?: string;
}

export interface TransferProgress {
  transferId: string;
  direction: TransferDirection;
  totalBytes: number;
  bytesTransferred: number;
  totalFiles: number;
  filesTransferred: number;
  currentFile: string;
  throughputMbps: number;
  etaSeconds: number;
  state: TransferState;
}

export interface TransferStats {
  bytesSent: number;
  bytesReceived: number;
  throughputMbps: number;
  rttMs: number;
  rttP50Ms: number;
  rttP99Ms: number;
  lossPercent: number;
  cpuPercent: number;
  diskWriteMbps: number;
  activeStreams: number;
  durationMs: number;
  filesTransferred: number;
  filesPerSec: number;
}

export interface TransferSession {
  id: string;
  peerDevice: DeviceInfo;
  direction: TransferDirection;
  files: FileEntryMeta[];
  progress: TransferProgress;
  stats?: TransferStats;
  createdAt: number;
}

// ─── API Response Types ────────────────────────────────────────

export interface PaginatedResponse<T> {
  data: T[];
  page: number;
  pageSize: number;
  totalItems: number;
  totalPages: number;
  hasNextPage: boolean;
}

export interface ApiError {
  code: string;
  message: string;
  details?: Record<string, unknown>;
}

export interface AuthTokens {
  accessToken: string;
  refreshToken: string;
  expiresAt: number;
}

export interface UserProfile {
  id: string;
  deviceName: string;
  deviceId: DeviceId;
  createdAt: number;
}

// ─── Settings ──────────────────────────────────────────────────

export interface AppSettings {
  theme: 'light' | 'dark' | 'system';
  saveLocation: string;
  autoAcceptFromPaired: boolean;
  showTransferNotifications: boolean;
  maxParallelStreams: number;
  enableResume: boolean;
  quicPort: number;
  tcpPort: number;
}

export const DEFAULT_SETTINGS: AppSettings = {
  theme: 'system',
  saveLocation: 'SwiftDrop',
  autoAcceptFromPaired: false,
  showTransferNotifications: true,
  maxParallelStreams: 4,
  enableResume: true,
  quicPort: 42069,
  tcpPort: 42070,
};

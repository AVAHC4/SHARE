// ─── Utility Functions ─────────────────────────────────────────

/** Format bytes into human-readable string */
export function formatBytes(bytes: number, decimals = 1): string {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return `${parseFloat((bytes / Math.pow(k, i)).toFixed(decimals))} ${sizes[i]}`;
}

/** Format throughput in Mbps */
export function formatThroughput(mbps: number): string {
  if (mbps >= 1000) return `${(mbps / 1000).toFixed(1)} Gbps`;
  if (mbps >= 1) return `${mbps.toFixed(1)} Mbps`;
  return `${(mbps * 1000).toFixed(0)} Kbps`;
}

/** Format seconds into remaining time string */
export function formatEta(seconds: number): string {
  if (!isFinite(seconds) || seconds <= 0) return '--';
  if (seconds < 60) return `${Math.ceil(seconds)}s`;
  if (seconds < 3600) {
    const m = Math.floor(seconds / 60);
    const s = Math.ceil(seconds % 60);
    return `${m}m ${s}s`;
  }
  const h = Math.floor(seconds / 3600);
  const m = Math.ceil((seconds % 3600) / 60);
  return `${h}h ${m}m`;
}

/** Format duration in ms to human-readable */
export function formatDuration(ms: number): string {
  return formatEta(ms / 1000);
}

/** Format a transfer percentage */
export function formatPercent(ratio: number): string {
  return `${Math.min(100, Math.round(ratio * 100))}%`;
}

/** Format a timestamp to relative time (e.g., "2m ago") */
export function formatRelativeTime(timestamp: number): string {
  const now = Date.now();
  const diff = now - timestamp;

  if (diff < 60_000) return 'just now';
  if (diff < 3600_000) return `${Math.floor(diff / 60_000)}m ago`;
  if (diff < 86400_000) return `${Math.floor(diff / 3600_000)}h ago`;
  return `${Math.floor(diff / 86400_000)}d ago`;
}

/** Truncate filename keeping extension */
export function truncateFilename(name: string, maxLen = 28): string {
  if (name.length <= maxLen) return name;
  const ext = name.includes('.') ? name.slice(name.lastIndexOf('.')) : '';
  const base = name.slice(0, name.length - ext.length);
  const keepLen = maxLen - ext.length - 2; // 2 for ".."
  return `${base.slice(0, keepLen)}..${ext}`;
}

/** Get file icon name based on extension */
export function getFileIcon(filename: string): string {
  const ext = filename.split('.').pop()?.toLowerCase() ?? '';
  const iconMap: Record<string, string> = {
    // Images
    jpg: 'image', jpeg: 'image', png: 'image', gif: 'image',
    webp: 'image', svg: 'image', heic: 'image', heif: 'image',
    // Videos
    mp4: 'film', mov: 'film', avi: 'film', mkv: 'film', webm: 'film',
    // Audio
    mp3: 'music', wav: 'music', aac: 'music', flac: 'music',
    // Documents
    pdf: 'file-text', doc: 'file-text', docx: 'file-text', txt: 'file-text',
    // Archives
    zip: 'archive', gz: 'archive', tar: 'archive', rar: 'archive',
    // Code
    ts: 'code', tsx: 'code', js: 'code', py: 'code', rs: 'code', swift: 'code',
  };
  return iconMap[ext] || 'file';
}

/** Generate stable color from device ID for avatar */
export function deviceColor(deviceId: string): string {
  const hues = [210, 340, 150, 40, 280, 180, 20, 260];
  let hash = 0;
  for (let i = 0; i < deviceId.length; i++) {
    hash = ((hash << 5) - hash + deviceId.charCodeAt(i)) | 0;
  }
  const hue = hues[Math.abs(hash) % hues.length];
  return `hsl(${hue}, 65%, 55%)`;
}

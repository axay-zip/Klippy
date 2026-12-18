export type ClipKind = "text" | "image" | "rich" | "other";

export type OpenMode = "hotkey" | "tray";

export type KeySource = "os_keyring" | "local_key_file" | "ephemeral_test";

export interface ClipSummary {
  id: number;
  kind: ClipKind;
  mimeType: string;
  contentHash: string;
  previewText: string;
  byteSize: number;
  metaInfo: string | null;
  hasThumbnail: boolean;
  isFavorite: boolean;
  createdAt: number;
  lastUsedAt: number;
}

export interface ClipDetail {
  id: number;
  kind: ClipKind;
  mimeType: string;
  textContent: string | null;
  imageDataUrl: string | null;
  truncated: boolean;
  byteSize: number;
}

export interface AppConfig {
  customShortcut: string;
  favoritesFilterKey: string;
  maxHistoryItems: number;
  maxItemBytes: number;
  pasteOnHotkeySelect: boolean;
  autostart: boolean;
  monitoringPaused: boolean;
  theme: string;
  excludedApps: string[];
}

export interface AppStatus {
  config: AppConfig;
  keySource: KeySource;
  canSimulatePaste: boolean;
  shortcutError: string | null;
  openMode: OpenMode;
  totalClips: number;
}

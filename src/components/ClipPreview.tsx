import { Copy, CornerDownLeft, FileType, Star } from "lucide-react";
import type { ClipDetail, ClipSummary, OpenMode } from "../types";

interface ClipPreviewProps {
  clip: ClipSummary | null;
  detail: ClipDetail | null;
  loading: boolean;
  openMode: OpenMode;
  pasteOnHotkey: boolean;
  onActivate: (clip: ClipSummary, plainOnly: boolean) => void;
  onCopyOnly: (clip: ClipSummary) => void;
  onToggleFavorite: (clip: ClipSummary) => void;
  isDark: boolean;
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function ClipPreview({
  clip,
  detail,
  loading,
  openMode,
  pasteOnHotkey,
  onActivate,
  onCopyOnly,
  onToggleFavorite,
  isDark,
}: ClipPreviewProps) {
  if (!clip) {
    return (
      <div className="flex h-full items-center justify-center p-4 text-xs text-zinc-500">
        Select an item to preview
      </div>
    );
  }

  const willPaste = openMode === "hotkey" && pasteOnHotkey;

  return (
    <div
      className={`flex h-full flex-col border-l ${
        isDark ? "border-zinc-800 bg-zinc-950/50" : "border-zinc-200 bg-zinc-50/70"
      }`}
    >
      <div className="klippy-scroll flex-1 overflow-auto p-3">
        {loading ? (
          <div className="text-xs text-zinc-500">Decrypting preview…</div>
        ) : detail?.imageDataUrl && detail.kind === "image" ? (
          <div className="flex h-full items-center justify-center">
            <img
              src={detail.imageDataUrl}
              alt="Full clipboard preview"
              className="max-h-full max-w-full rounded-md border border-zinc-700/50 object-contain"
            />
          </div>
        ) : (
          <div className="space-y-3">
            {detail?.imageDataUrl && (
              <div className="flex justify-center">
                <img
                  src={detail.imageDataUrl}
                  alt="Media file thumbnail"
                  className="max-h-36 rounded-md border border-zinc-700/50 object-contain"
                />
              </div>
            )}
            <pre
              className={`whitespace-pre-wrap break-words font-mono text-[11px] leading-relaxed ${
                isDark ? "text-zinc-200" : "text-zinc-800"
              }`}
            >
              {detail?.textContent ?? clip.previewText}
            </pre>
          </div>
        )}
        {detail?.truncated && (
          <p className="mt-2 text-[10px] text-amber-400">
            Preview truncated at 64 KB (full encrypted payload is intact for pasting).
          </p>
        )}
      </div>

      <div
        className={`border-t px-3 py-2 text-[11px] ${
          isDark ? "border-zinc-800 bg-zinc-900/70" : "border-zinc-200 bg-white/80"
        }`}
      >
        <div className="mb-2 flex items-center justify-between text-[10px] text-zinc-500">
          <span>
            {clip.mimeType} · {formatBytes(clip.byteSize)}
          </span>
          <span>{new Date(clip.createdAt).toLocaleTimeString()}</span>
        </div>
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => onActivate(clip, false)}
            className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-md bg-indigo-600 px-2.5 py-1.5 text-xs font-medium text-white transition hover:bg-indigo-500"
          >
            <CornerDownLeft className="h-3.5 w-3.5" />
            {willPaste ? "Paste" : "Copy to Clipboard"}
          </button>
          {clip.kind === "rich" && (
            <button
              type="button"
              onClick={() => onActivate(clip, true)}
              title="Paste/Copy as Plain Text (Shift+Enter)"
              className={`inline-flex items-center gap-1 rounded-md border px-2 py-1.5 text-xs transition ${
                isDark
                  ? "border-zinc-700 text-zinc-300 hover:bg-zinc-800"
                  : "border-zinc-300 text-zinc-700 hover:bg-zinc-200"
              }`}
            >
              <FileType className="h-3.5 w-3.5" />
              Plain
            </button>
          )}
          <button
            type="button"
            onClick={() => onCopyOnly(clip)}
            title="Copy only"
            className={`rounded-md border p-1.5 transition ${
              isDark
                ? "border-zinc-700 text-zinc-300 hover:bg-zinc-800"
                : "border-zinc-300 text-zinc-700 hover:bg-zinc-200"
            }`}
          >
            <Copy className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={() => onToggleFavorite(clip)}
            title="Favorite"
            className={`rounded-md border p-1.5 transition ${
              isDark
                ? "border-zinc-700 text-zinc-300 hover:bg-zinc-800"
                : "border-zinc-300 text-zinc-700 hover:bg-zinc-200"
            }`}
          >
            <Star
              className={`h-3.5 w-3.5 ${
                clip.isFavorite ? "fill-amber-400 text-amber-400" : ""
              }`}
            />
          </button>
        </div>
      </div>
    </div>
  );
}

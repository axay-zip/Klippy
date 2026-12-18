import { useEffect, useRef } from "react";
import { Copy, FileText, Image as ImageIcon, Link2, Sparkles, Star, Trash2 } from "lucide-react";
import type { ClipSummary } from "../types";

interface ClipListProps {
  clips: ClipSummary[];
  selectedIndex: number;
  thumbnails: Record<number, string>;
  onSelectIndex: (idx: number) => void;
  onActivateClip: (clip: ClipSummary, plainOnly: boolean) => void;
  onCopyClip: (clip: ClipSummary) => void;
  onToggleFavorite: (clip: ClipSummary) => void;
  onDeleteClip: (clip: ClipSummary) => void;
  isDark: boolean;
}

function formatRelativeTime(epochMs: number): string {
  const diffSec = Math.max(0, Math.floor((Date.now() - epochMs) / 1000));
  if (diffSec < 60) return "now";
  if (diffSec < 3600) return `${Math.floor(diffSec / 60)}m`;
  if (diffSec < 86400) return `${Math.floor(diffSec / 3600)}h`;
  return `${Math.floor(diffSec / 86400)}d`;
}

function extractHexColor(text: string): string | null {
  const trimmed = text.trim();
  return /^#([0-9a-fA-F]{3}|[0-9a-fA-F]{6}|[0-9a-fA-F]{8})$/.test(trimmed) ? trimmed : null;
}

function KindBadge({ clip, isDark }: { clip: ClipSummary; isDark: boolean }) {
  const isUrl = clip.metaInfo === "URL";
  const base = isDark ? "bg-zinc-800 text-zinc-300" : "bg-zinc-200/80 text-zinc-700";

  if (clip.kind === "image") {
    return (
      <span className={`inline-flex items-center gap-1 rounded px-1.5 py-0.5 text-[10px] ${base}`}>
        <ImageIcon className="h-2.5 w-2.5 text-sky-400" />
        Img
      </span>
    );
  }
  if (clip.kind === "rich") {
    return (
      <span className={`inline-flex items-center gap-1 rounded px-1.5 py-0.5 text-[10px] ${base}`}>
        <Sparkles className="h-2.5 w-2.5 text-purple-400" />
        Rich
      </span>
    );
  }
  if (isUrl) {
    return (
      <span className={`inline-flex items-center gap-1 rounded px-1.5 py-0.5 text-[10px] ${base}`}>
        <Link2 className="h-2.5 w-2.5 text-emerald-400" />
        URL
      </span>
    );
  }
  return (
    <span className={`inline-flex items-center gap-1 rounded px-1.5 py-0.5 text-[10px] ${base}`}>
      <FileText className="h-2.5 w-2.5 text-zinc-400" />
      {clip.kind === "other" ? "File/Bin" : "Text"}
    </span>
  );
}

export function ClipList({
  clips,
  selectedIndex,
  thumbnails,
  onSelectIndex,
  onActivateClip,
  onCopyClip,
  onToggleFavorite,
  onDeleteClip,
  isDark,
}: ClipListProps) {
  const itemRefs = useRef<Array<HTMLDivElement | null>>([]);

  useEffect(() => {
    itemRefs.current[selectedIndex]?.scrollIntoView({ block: "nearest" });
  }, [selectedIndex]);

  if (clips.length === 0) {
    return (
      <div className="flex h-full flex-col items-center justify-center p-6 text-center text-xs text-zinc-500">
        <p className="font-medium text-zinc-400">No clipboard items match</p>
        <p className="mt-1">Copy text, links, images, or rich snippets to capture them offline.</p>
      </div>
    );
  }

  return (
    <div className="klippy-scroll h-full overflow-y-auto p-1.5">
      {clips.map((clip, idx) => {
        const isSelected = idx === selectedIndex;
        const hexColor = clip.kind === "text" ? extractHexColor(clip.previewText) : null;
        const thumbUrl = thumbnails[clip.id];

        return (
          <div
            key={clip.id}
            ref={(el) => {
              itemRefs.current[idx] = el;
            }}
            onMouseEnter={() => onSelectIndex(idx)}
            onClick={() => onActivateClip(clip, false)}
            className={`group mb-1 flex cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-2 transition ${
              isSelected
                ? isDark
                  ? "bg-indigo-500/20 ring-1 ring-indigo-500/50"
                  : "bg-indigo-50 ring-1 ring-indigo-400/60"
                : isDark
                  ? "hover:bg-zinc-800/60"
                  : "hover:bg-zinc-100"
            }`}
          >
            <div className="w-4 shrink-0 text-center text-[10px] font-medium text-zinc-500">
              {idx < 9 ? idx + 1 : ""}
            </div>

            {clip.hasThumbnail && thumbUrl ? (
              <img
                src={thumbUrl}
                alt="Clipboard preview"
                className="h-9 w-9 shrink-0 rounded border border-zinc-700/60 object-cover"
              />
            ) : hexColor ? (
              <div
                className="h-6 w-6 shrink-0 rounded border border-white/20 shadow-inner"
                style={{ backgroundColor: hexColor }}
                title={hexColor}
              />
            ) : null}

            <div className="min-w-0 flex-1">
              <p
                className={`truncate text-xs font-medium ${
                  isDark ? "text-zinc-100" : "text-zinc-900"
                }`}
              >
                {clip.previewText}
              </p>
              <div className="mt-1 flex items-center gap-2 text-[10px] text-zinc-500">
                <KindBadge clip={clip} isDark={isDark} />
                {clip.metaInfo && clip.metaInfo !== "URL" && <span>{clip.metaInfo}</span>}
                <span>{formatRelativeTime(clip.lastUsedAt)}</span>
              </div>
            </div>

            <div className="flex shrink-0 items-center gap-0.5">
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  onToggleFavorite(clip);
                }}
                title="Toggle favorite (Ctrl+D)"
                className={`rounded p-1 transition ${
                  clip.isFavorite
                    ? "text-amber-400"
                    : "text-zinc-500 opacity-0 group-hover:opacity-100 hover:text-amber-400"
                }`}
              >
                <Star className={`h-3.5 w-3.5 ${clip.isFavorite ? "fill-amber-400" : ""}`} />
              </button>
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  onCopyClip(clip);
                }}
                title="Copy only (Ctrl+C)"
                className="rounded p-1 text-zinc-500 opacity-0 transition group-hover:opacity-100 hover:text-indigo-400"
              >
                <Copy className="h-3.5 w-3.5" />
              </button>
              <button
                type="button"
                onClick={(e) => {
                  e.stopPropagation();
                  onDeleteClip(clip);
                }}
                title="Delete (Del)"
                className="rounded p-1 text-zinc-500 opacity-0 transition group-hover:opacity-100 hover:text-rose-400"
              >
                <Trash2 className="h-3.5 w-3.5" />
              </button>
            </div>
          </div>
        );
      })}
    </div>
  );
}

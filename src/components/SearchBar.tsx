import React from "react";
import { Pause, Play, Search, Settings, Star, X } from "lucide-react";
import type { OpenMode } from "../types";

interface SearchBarProps {
  inputRef: React.RefObject<HTMLInputElement | null>;
  query: string;
  onQueryChange: (val: string) => void;
  favoritesOnly: boolean;
  onToggleFavorites: () => void;
  favoritesFilterKey: string;
  monitoringPaused: boolean;
  onTogglePaused: () => void;
  onOpenSettings: () => void;
  onClose: () => void;
  openMode: OpenMode;
  pasteOnHotkey: boolean;
  isDark: boolean;
}

export function SearchBar({
  inputRef,
  query,
  onQueryChange,
  favoritesOnly,
  onToggleFavorites,
  favoritesFilterKey,
  monitoringPaused,
  onTogglePaused,
  onOpenSettings,
  onClose,
  openMode,
  pasteOnHotkey,
  isDark,
}: SearchBarProps) {
  const isPasteMode = openMode === "hotkey" && pasteOnHotkey;

  return (
    <div
      className={`border-b px-3.5 py-2.5 ${
        isDark ? "border-zinc-800 bg-zinc-900/90" : "border-zinc-200 bg-white/95"
      }`}
    >
      <div
        data-tauri-drag-region
        className="mb-2 flex items-center justify-between text-[11px] font-medium"
      >
        <div className="flex items-center gap-2" data-tauri-drag-region>
          <span
            className={`inline-flex items-center gap-1 rounded-md px-1.5 py-0.5 text-[10px] font-semibold tracking-wide uppercase ${
              isPasteMode
                ? "bg-indigo-500/15 text-indigo-400"
                : "bg-emerald-500/15 text-emerald-400"
            }`}
          >
            {isPasteMode ? "Floating · Auto-Paste" : "Tray · Copy Only"}
          </span>
          {monitoringPaused && (
            <span className="rounded-md bg-amber-500/15 px-1.5 py-0.5 text-[10px] font-semibold text-amber-400">
              Monitoring Paused
            </span>
          )}
        </div>

        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={onTogglePaused}
            title={monitoringPaused ? "Resume monitoring" : "Pause monitoring"}
            className={`rounded-md p-1 transition ${
              isDark
                ? "text-zinc-400 hover:bg-zinc-800 hover:text-zinc-100"
                : "text-zinc-500 hover:bg-zinc-100 hover:text-zinc-900"
            }`}
          >
            {monitoringPaused ? <Play className="h-3.5 w-3.5" /> : <Pause className="h-3.5 w-3.5" />}
          </button>
          <button
            type="button"
            onClick={onOpenSettings}
            title="Settings"
            className={`rounded-md p-1 transition ${
              isDark
                ? "text-zinc-400 hover:bg-zinc-800 hover:text-zinc-100"
                : "text-zinc-500 hover:bg-zinc-100 hover:text-zinc-900"
            }`}
          >
            <Settings className="h-3.5 w-3.5" />
          </button>
          <button
            type="button"
            onClick={onClose}
            title="Hide (Esc)"
            className={`rounded-md p-1 transition ${
              isDark
                ? "text-zinc-400 hover:bg-zinc-800 hover:text-zinc-100"
                : "text-zinc-500 hover:bg-zinc-100 hover:text-zinc-900"
            }`}
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      <div className="flex items-center gap-2">
        <div
          className={`flex flex-1 items-center gap-2 rounded-lg border px-2.5 py-1.5 ${
            isDark
              ? "border-zinc-700/80 bg-zinc-950/70 focus-within:border-indigo-500/70"
              : "border-zinc-300 bg-zinc-50 focus-within:border-indigo-500"
          }`}
        >
          <Search className="h-4 w-4 shrink-0 text-zinc-400" />
          <input
            ref={inputRef}
            type="text"
            value={query}
            onChange={(e) => onQueryChange(e.target.value)}
            placeholder="Search encrypted clips…"
            className={`w-full bg-transparent text-sm outline-none ${
              isDark
                ? "text-zinc-100 placeholder:text-zinc-500"
                : "text-zinc-900 placeholder:text-zinc-400"
            }`}
          />
          {query && (
            <button
              type="button"
              onClick={() => onQueryChange("")}
              className="text-zinc-400 hover:text-zinc-200"
              title="Clear search"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          )}
        </div>

        <button
          type="button"
          onClick={onToggleFavorites}
          title={`Toggle Favorites (${favoritesFilterKey})`}
          className={`flex shrink-0 items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-xs font-medium transition ${
            favoritesOnly
              ? "border-amber-400/50 bg-amber-500/15 text-amber-400"
              : isDark
                ? "border-zinc-700/80 bg-zinc-800/70 text-zinc-300 hover:bg-zinc-800"
                : "border-zinc-300 bg-zinc-100 text-zinc-700 hover:bg-zinc-200"
          }`}
        >
          <Star className={`h-3.5 w-3.5 ${favoritesOnly ? "fill-amber-400 text-amber-400" : ""}`} />
          <span>{favoritesOnly ? "Favorites" : "All"}</span>
          <kbd
            className={`rounded px-1 py-0.5 text-[10px] ${
              isDark ? "bg-zinc-900/90 text-zinc-400" : "bg-white text-zinc-500"
            }`}
          >
            {favoritesFilterKey}
          </kbd>
        </button>
      </div>
    </div>
  );
}

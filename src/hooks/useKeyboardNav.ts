import { useEffect } from "react";
import type { ClipSummary } from "../types";

interface UseKeyboardNavOptions {
  enabled: boolean;
  clips: ClipSummary[];
  selectedIndex: number;
  setSelectedIndex: (fn: (prev: number) => number) => void;
  query: string;
  favoritesFilterKey: string;
  onToggleFavoritesOnly: () => void;
  onActivateClip: (clip: ClipSummary, plainOnly: boolean) => void;
  onCopyClip: (clip: ClipSummary) => void;
  onToggleFavorite: (clip: ClipSummary) => void;
  onDeleteClip: (clip: ClipSummary) => void;
  onEscape: () => void;
}

export function useKeyboardNav({
  enabled,
  clips,
  selectedIndex,
  setSelectedIndex,
  query,
  favoritesFilterKey,
  onToggleFavoritesOnly,
  onActivateClip,
  onCopyClip,
  onToggleFavorite,
  onDeleteClip,
  onEscape,
}: UseKeyboardNavOptions) {
  useEffect(() => {
    if (!enabled) return;

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        onEscape();
        return;
      }

      if (e.key === "ArrowDown") {
        e.preventDefault();
        if (clips.length > 0) {
          setSelectedIndex((prev) => Math.min(clips.length - 1, prev + 1));
        }
        return;
      }

      if (e.key === "ArrowUp") {
        e.preventDefault();
        if (clips.length > 0) {
          setSelectedIndex((prev) => Math.max(0, prev - 1));
        }
        return;
      }

      const favKey = favoritesFilterKey.trim();
      if (favKey === "Tab" && e.key === "Tab" && !e.ctrlKey && !e.metaKey && !e.altKey) {
        e.preventDefault();
        onToggleFavoritesOnly();
        return;
      }
      if (
        favKey.length === 1 &&
        query.length === 0 &&
        !e.ctrlKey &&
        !e.metaKey &&
        !e.altKey &&
        e.key.toLowerCase() === favKey.toLowerCase()
      ) {
        e.preventDefault();
        onToggleFavoritesOnly();
        return;
      }

      const selected = clips[selectedIndex];
      if (!selected) return;

      if (e.key === "Enter") {
        if (e.target instanceof HTMLButtonElement || e.target instanceof HTMLSelectElement) {
          return;
        }
        e.preventDefault();
        onActivateClip(selected, e.shiftKey);
        return;
      }

      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "d") {
        e.preventDefault();
        onToggleFavorite(selected);
        return;
      }

      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "c") {
        const hasTextSelection = Boolean(window.getSelection()?.toString());
        if (!hasTextSelection) {
          e.preventDefault();
          onCopyClip(selected);
        }
        return;
      }

      if ((e.ctrlKey || e.metaKey) && e.key >= "1" && e.key <= "9") {
        const idx = Number(e.key) - 1;
        if (clips[idx]) {
          e.preventDefault();
          onActivateClip(clips[idx], e.shiftKey);
        }
        return;
      }

      if (e.key === "Delete" || ((e.ctrlKey || e.metaKey) && e.key === "Backspace")) {
        e.preventDefault();
        onDeleteClip(selected);
      }
    };

    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [
    enabled,
    clips,
    selectedIndex,
    setSelectedIndex,
    query,
    favoritesFilterKey,
    onToggleFavoritesOnly,
    onActivateClip,
    onCopyClip,
    onToggleFavorite,
    onDeleteClip,
    onEscape,
  ]);
}

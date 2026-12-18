import { useCallback, useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { AlertTriangle } from "lucide-react";

import { ClipList } from "./components/ClipList";
import { ClipPreview } from "./components/ClipPreview";
import { SearchBar } from "./components/SearchBar";
import { SettingsModal } from "./components/SettingsModal";
import { useKeyboardNav } from "./hooks/useKeyboardNav";
import type { AppConfig, AppStatus, ClipDetail, ClipSummary, OpenMode } from "./types";

export default function App() {
  const searchInputRef = useRef<HTMLInputElement | null>(null);

  const [status, setStatus] = useState<AppStatus | null>(null);
  const [openMode, setOpenMode] = useState<OpenMode>("hotkey");
  const [clips, setClips] = useState<ClipSummary[]>([]);
  const [query, setQuery] = useState("");
  const [favoritesOnly, setFavoritesOnly] = useState(false);
  const [selectedIndex, setSelectedIndex] = useState(0);
  const [thumbnails, setThumbnails] = useState<Record<number, string>>({});
  const [detail, setDetail] = useState<ClipDetail | null>(null);
  const [loadingDetail, setLoadingDetail] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [toast, setToast] = useState<string | null>(null);

  const showToast = useCallback((msg: string) => {
    setToast(msg);
    window.setTimeout(() => {
      setToast((curr) => (curr === msg ? null : curr));
    }, 2200);
  }, []);

  const fetchStatus = useCallback(async () => {
    const next = await invoke<AppStatus>("get_app_status");
    setStatus(next);
    setOpenMode(next.openMode);
  }, []);

  const fetchClips = useCallback(async (q: string, favOnly: boolean) => {
    const list = await invoke<ClipSummary[]>("list_clips", {
      query: q,
      favoritesOnly: favOnly,
      limit: 200,
    });
    setClips(list);
    setSelectedIndex((prev) => (list.length === 0 ? 0 : Math.min(prev, list.length - 1)));
  }, []);

  useEffect(() => {
    void fetchStatus();
    void fetchClips("", false);
  }, [fetchStatus, fetchClips]);

  useEffect(() => {
    void fetchClips(query, favoritesOnly);
  }, [query, favoritesOnly, fetchClips]);

  useEffect(() => {
    const unlisteners: Array<Promise<() => void>> = [];

    unlisteners.push(
      listen<{ openMode: OpenMode; openSettings: boolean }>("klippy://opened", (event) => {
        setOpenMode(event.payload.openMode);
        setQuery("");
        setSelectedIndex(0);
        setSettingsOpen(Boolean(event.payload.openSettings));
        void fetchStatus();
        void fetchClips("", favoritesOnly);
        window.setTimeout(() => searchInputRef.current?.focus(), 20);
      })
    );

    unlisteners.push(
      listen<boolean>("klippy://favorites-only", (event) => {
        setFavoritesOnly(Boolean(event.payload));
        setSelectedIndex(0);
      })
    );

    unlisteners.push(
      listen("klippy://clips-updated", () => {
        void fetchClips(query, favoritesOnly);
      })
    );

    unlisteners.push(
      listen("klippy://state-changed", () => {
        void fetchStatus();
      })
    );

    return () => {
      for (const p of unlisteners) {
        void p.then((unlisten) => unlisten());
      }
    };
  }, [favoritesOnly, fetchClips, fetchStatus, query]);

  // Lazy-load thumbnails for visible image or media-file clips
  useEffect(() => {
    const missing = clips
      .slice(0, 40)
      .filter((c) => c.hasThumbnail && !thumbnails[c.id]);

    if (missing.length === 0) return;

    let cancelled = false;
    for (const item of missing) {
      void invoke<string | null>("get_clip_thumbnail", { id: item.id }).then((url) => {
        if (!cancelled && url) {
          setThumbnails((prev) => ({ ...prev, [item.id]: url }));
        }
      });
    }
    return () => {
      cancelled = true;
    };
  }, [clips, thumbnails]);

  const selectedClip = clips[selectedIndex] ?? null;

  // Lazy-load full detail for the currently highlighted clip
  useEffect(() => {
    if (!selectedClip) {
      setDetail(null);
      return;
    }
    let cancelled = false;
    setLoadingDetail(true);
    void invoke<ClipDetail>("get_clip_detail", { id: selectedClip.id })
      .then((d) => {
        if (!cancelled) setDetail(d);
      })
      .finally(() => {
        if (!cancelled) setLoadingDetail(false);
      });
    return () => {
      cancelled = true;
    };
  }, [selectedClip]);

  const handleActivateClip = useCallback(
    async (clip: ClipSummary, plainOnly: boolean) => {
      const simulatePaste =
        openMode === "hotkey" && Boolean(status?.config.pasteOnHotkeySelect ?? true);
      const res = await invoke<{ outcome: string }>("select_clip", {
        id: clip.id,
        simulatePaste,
        plainOnly,
      });
      if (res.outcome !== "pasted") {
        showToast("Copied — press Ctrl+V to paste");
      }
    },
    [openMode, status, showToast]
  );

  const handleCopyOnly = useCallback(
    async (clip: ClipSummary) => {
      await invoke("select_clip", {
        id: clip.id,
        simulatePaste: false,
        plainOnly: false,
      });
      showToast("Copied to clipboard");
    },
    [showToast]
  );

  const handleToggleFavorite = useCallback(
    async (clip: ClipSummary) => {
      await invoke("toggle_favorite", { id: clip.id });
      await fetchClips(query, favoritesOnly);
    },
    [fetchClips, query, favoritesOnly]
  );

  const handleDeleteClip = useCallback(
    async (clip: ClipSummary) => {
      await invoke("delete_clip", { id: clip.id });
      await fetchClips(query, favoritesOnly);
    },
    [fetchClips, query, favoritesOnly]
  );

  const handleHide = useCallback(() => {
    if (settingsOpen) {
      setSettingsOpen(false);
    } else {
      void invoke("hide_window");
    }
  }, [settingsOpen]);

  useKeyboardNav({
    enabled: !settingsOpen,
    clips,
    selectedIndex,
    setSelectedIndex,
    query,
    favoritesFilterKey: status?.config.favoritesFilterKey ?? "Tab",
    onToggleFavoritesOnly: () => {
      setFavoritesOnly((f) => !f);
      setSelectedIndex(0);
    },
    onActivateClip: (clip, plain) => void handleActivateClip(clip, plain),
    onCopyClip: (clip) => void handleCopyOnly(clip),
    onToggleFavorite: (clip) => void handleToggleFavorite(clip),
    onDeleteClip: (clip) => void handleDeleteClip(clip),
    onEscape: handleHide,
  });

  const isDark = (status?.config.theme ?? "dark") !== "light";
  const pasteOnHotkey = status?.config.pasteOnHotkeySelect ?? true;

  return (
    <div
      className={`relative flex h-screen w-screen flex-col overflow-hidden rounded-2xl border shadow-2xl ${
        isDark
          ? "border-zinc-700/80 bg-zinc-900/95 text-zinc-100"
          : "border-zinc-300 bg-white/95 text-zinc-900"
      }`}
    >
      <SearchBar
        inputRef={searchInputRef}
        query={query}
        onQueryChange={(val) => {
          setQuery(val);
          setSelectedIndex(0);
        }}
        favoritesOnly={favoritesOnly}
        onToggleFavorites={() => {
          setFavoritesOnly((f) => !f);
          setSelectedIndex(0);
        }}
        favoritesFilterKey={status?.config.favoritesFilterKey ?? "Tab"}
        monitoringPaused={status?.config.monitoringPaused ?? false}
        onTogglePaused={() => void invoke("toggle_monitoring_paused").then(() => fetchStatus())}
        onOpenSettings={() => setSettingsOpen(true)}
        onClose={() => void invoke("hide_window")}
        openMode={openMode}
        pasteOnHotkey={pasteOnHotkey}
        isDark={isDark}
      />

      {status?.shortcutError && (
        <div className="flex items-center justify-between border-b border-amber-500/30 bg-amber-500/10 px-3.5 py-1.5 text-[11px] text-amber-300">
          <span className="flex items-center gap-1.5">
            <AlertTriangle className="h-3.5 w-3.5 shrink-0" />
            {status.shortcutError}
          </span>
          <button
            type="button"
            onClick={() => setSettingsOpen(true)}
            className="underline hover:text-amber-200"
          >
            Rebind
          </button>
        </div>
      )}

      <div className="grid min-h-0 flex-1 grid-cols-12">
        <div className="col-span-7 min-h-0">
          <ClipList
            clips={clips}
            selectedIndex={selectedIndex}
            thumbnails={thumbnails}
            onSelectIndex={setSelectedIndex}
            onActivateClip={(clip, plain) => void handleActivateClip(clip, plain)}
            onCopyClip={(clip) => void handleCopyOnly(clip)}
            onToggleFavorite={(clip) => void handleToggleFavorite(clip)}
            onDeleteClip={(clip) => void handleDeleteClip(clip)}
            isDark={isDark}
          />
        </div>
        <div className="col-span-5 min-h-0">
          <ClipPreview
            clip={selectedClip}
            detail={detail}
            loading={loadingDetail}
            openMode={openMode}
            pasteOnHotkey={pasteOnHotkey}
            onActivate={(clip, plain) => void handleActivateClip(clip, plain)}
            onCopyOnly={(clip) => void handleCopyOnly(clip)}
            onToggleFavorite={(clip) => void handleToggleFavorite(clip)}
            isDark={isDark}
          />
        </div>
      </div>

      <div
        className={`flex items-center justify-between border-t px-3.5 py-1.5 text-[10px] ${
          isDark
            ? "border-zinc-800 bg-zinc-950/70 text-zinc-500"
            : "border-zinc-200 bg-zinc-100 text-zinc-600"
        }`}
      >
        <div className="flex items-center gap-3">
          <span>
            <kbd className="font-semibold">↵</kbd>{" "}
            {openMode === "hotkey" && pasteOnHotkey ? "Paste" : "Copy"}
          </span>
          <span>
            <kbd className="font-semibold">⇧↵</kbd> Plain
          </span>
          <span>
            <kbd className="font-semibold">{status?.config.favoritesFilterKey ?? "Tab"}</kbd>{" "}
            Favorites
          </span>
          <span>
            <kbd className="font-semibold">Ctrl+D</kbd> Star
          </span>
          <span>
            <kbd className="font-semibold">Esc</kbd> Hide
          </span>
        </div>
        <div>
          {clips.length} shown · {status?.totalClips ?? clips.length} stored
        </div>
      </div>

      {toast && (
        <div className="pointer-events-none absolute bottom-10 left-1/2 -translate-x-1/2 rounded-full bg-zinc-800 px-3 py-1 text-xs font-medium text-zinc-100 shadow-lg ring-1 ring-white/10">
          {toast}
        </div>
      )}

      {settingsOpen && status && (
        <SettingsModal
          config={status.config}
          keySource={status.keySource}
          canSimulatePaste={status.canSimulatePaste}
          onSave={async (next: AppConfig) => {
            const updated = await invoke<AppStatus>("update_config", { newConfig: next });
            setStatus(updated);
            await fetchClips(query, favoritesOnly);
          }}
          onClearNonFavorites={async () => {
            await invoke("clear_non_favorites");
            await fetchClips(query, favoritesOnly);
            await fetchStatus();
            showToast("Cleared non-favorite history");
          }}
          onClearAll={async () => {
            await invoke("clear_all");
            await fetchClips(query, favoritesOnly);
            await fetchStatus();
            showToast("Wiped all clips");
          }}
          onClose={() => setSettingsOpen(false)}
          isDark={isDark}
        />
      )}
    </div>
  );
}

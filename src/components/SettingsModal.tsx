import { useState } from "react";
import { ShieldCheck, Trash2, X } from "lucide-react";
import type { AppConfig, KeySource } from "../types";
import { ShortcutRecorder } from "./ShortcutRecorder";

interface SettingsModalProps {
  config: AppConfig;
  keySource: KeySource;
  canSimulatePaste: boolean;
  onSave: (next: AppConfig) => Promise<void>;
  onClearNonFavorites: () => Promise<void>;
  onClearAll: () => Promise<void>;
  onClose: () => void;
  isDark: boolean;
}

export function SettingsModal({
  config,
  keySource,
  canSimulatePaste,
  onSave,
  onClearNonFavorites,
  onClearAll,
  onClose,
  isDark,
}: SettingsModalProps) {
  const [draft, setDraft] = useState<AppConfig>(config);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [confirmWipeAll, setConfirmWipeAll] = useState(false);

  const handleSave = async () => {
    setSaving(true);
    setError(null);
    try {
      await onSave(draft);
      onClose();
    } catch (e) {
      setError(String(e));
    } finally {
      setSaving(false);
    }
  };

  const keySourceLabel =
    keySource === "os_keyring"
      ? "OS Keyring (Protected)"
      : keySource === "local_key_file"
        ? "Local Keyfile (0600 fallback — keyring unavailable)"
        : "Ephemeral";

  return (
    <div className="absolute inset-0 z-30 flex items-center justify-center bg-black/60 p-4 backdrop-blur-xs">
      <div
        className={`flex max-h-full w-full max-w-md flex-col overflow-hidden rounded-xl border shadow-2xl ${
          isDark
            ? "border-zinc-700 bg-zinc-900 text-zinc-100"
            : "border-zinc-300 bg-white text-zinc-900"
        }`}
      >
        <div
          className={`flex items-center justify-between border-b px-4 py-3 ${
            isDark ? "border-zinc-800" : "border-zinc-200"
          }`}
        >
          <h2 className="text-sm font-semibold">Klippy Settings</h2>
          <button
            type="button"
            onClick={onClose}
            className="rounded p-1 text-zinc-400 hover:text-zinc-200"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="klippy-scroll space-y-4 overflow-y-auto p-4 text-xs">
          <div>
            <label className="mb-1.5 block font-medium">Custom Floating Menu Shortcut</label>
            <ShortcutRecorder
              value={draft.customShortcut}
              onChange={(customShortcut) => setDraft({ ...draft, customShortcut })}
              isDark={isDark}
            />
            <p className="mt-1 text-[11px] text-zinc-500">
              Leaves your default OS copy/paste bindings untouched. Leave empty to use Tray mode only.
            </p>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="mb-1 block font-medium">Favorites Filter Key</label>
              <select
                value={draft.favoritesFilterKey}
                onChange={(e) => setDraft({ ...draft, favoritesFilterKey: e.target.value })}
                className={`w-full rounded-lg border px-2.5 py-1.5 ${
                  isDark ? "border-zinc-700 bg-zinc-800" : "border-zinc-300 bg-zinc-50"
                }`}
              >
                <option value="Tab">Tab</option>
                <option value="f">F (when search empty)</option>
                <option value="s">S (when search empty)</option>
              </select>
            </div>

            <div>
              <label className="mb-1 block font-medium">Theme</label>
              <select
                value={draft.theme}
                onChange={(e) => setDraft({ ...draft, theme: e.target.value })}
                className={`w-full rounded-lg border px-2.5 py-1.5 ${
                  isDark ? "border-zinc-700 bg-zinc-800" : "border-zinc-300 bg-zinc-50"
                }`}
              >
                <option value="dark">Dark</option>
                <option value="light">Light</option>
              </select>
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label className="mb-1 block font-medium">History Limit (non-favorites)</label>
              <select
                value={draft.maxHistoryItems}
                onChange={(e) =>
                  setDraft({ ...draft, maxHistoryItems: Number(e.target.value) })
                }
                className={`w-full rounded-lg border px-2.5 py-1.5 ${
                  isDark ? "border-zinc-700 bg-zinc-800" : "border-zinc-300 bg-zinc-50"
                }`}
              >
                <option value={100}>100 items</option>
                <option value={250}>250 items</option>
                <option value={500}>500 items</option>
                <option value={1000}>1,000 items</option>
                <option value={2000}>2,000 items</option>
              </select>
            </div>

            <div>
              <label className="mb-1 block font-medium">Max Item Size</label>
              <select
                value={draft.maxItemBytes}
                onChange={(e) => setDraft({ ...draft, maxItemBytes: Number(e.target.value) })}
                className={`w-full rounded-lg border px-2.5 py-1.5 ${
                  isDark ? "border-zinc-700 bg-zinc-800" : "border-zinc-300 bg-zinc-50"
                }`}
              >
                <option value={2 * 1024 * 1024}>2 MB</option>
                <option value={5 * 1024 * 1024}>5 MB</option>
                <option value={10 * 1024 * 1024}>10 MB</option>
                <option value={25 * 1024 * 1024}>25 MB</option>
              </select>
            </div>
          </div>

          <div className="space-y-2">
            <label className="flex cursor-pointer items-center justify-between rounded-lg border border-zinc-700/50 px-3 py-2">
              <span>Start Klippy at login</span>
              <input
                type="checkbox"
                checked={draft.autostart}
                onChange={(e) => setDraft({ ...draft, autostart: e.target.checked })}
                className="h-4 w-4 accent-indigo-500"
              />
            </label>

            <label className="flex cursor-pointer items-center justify-between rounded-lg border border-zinc-700/50 px-3 py-2">
              <div>
                <div>Direct paste from floating hotkey menu</div>
                <div className="text-[10px] text-zinc-500">
                  {canSimulatePaste
                    ? "Tray menu always copies only so you can paste manually."
                    : "Current session (e.g. Wayland) blocks key injection; copies to clipboard."}
                </div>
              </div>
              <input
                type="checkbox"
                checked={draft.pasteOnHotkeySelect}
                onChange={(e) =>
                  setDraft({ ...draft, pasteOnHotkeySelect: e.target.checked })
                }
                className="h-4 w-4 accent-indigo-500"
              />
            </label>
          </div>

          <div
            className={`rounded-lg border p-3 text-[11px] ${
              isDark
                ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-200"
                : "border-emerald-600/30 bg-emerald-50 text-emerald-900"
            }`}
          >
            <div className="mb-1 flex items-center gap-1.5 font-semibold">
              <ShieldCheck className="h-4 w-4 text-emerald-400" />
              Security & Isolation
            </div>
            <div>Encryption: AES-256-GCM (all payloads + previews)</div>
            <div>Key storage: {keySourceLabel}</div>
            <div>Network: Zero outbound connections · Strict CSP</div>
          </div>

          <div className="flex items-center gap-2 pt-1">
            <button
              type="button"
              onClick={() => void onClearNonFavorites()}
              className={`inline-flex flex-1 items-center justify-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-xs ${
                isDark
                  ? "border-zinc-700 hover:bg-zinc-800"
                  : "border-zinc-300 hover:bg-zinc-100"
              }`}
            >
              <Trash2 className="h-3.5 w-3.5" />
              Clear History
            </button>
            {confirmWipeAll ? (
              <button
                type="button"
                onClick={async () => {
                  await onClearAll();
                  setConfirmWipeAll(false);
                }}
                className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-lg bg-rose-600 px-2.5 py-1.5 text-xs font-medium text-white hover:bg-rose-500"
              >
                Confirm Wipe All?
              </button>
            ) : (
              <button
                type="button"
                onClick={() => setConfirmWipeAll(true)}
                className="inline-flex flex-1 items-center justify-center gap-1.5 rounded-lg border border-rose-500/40 px-2.5 py-1.5 text-xs text-rose-400 hover:bg-rose-500/10"
              >
                Wipe Including Favorites
              </button>
            )}
          </div>

          {error && (
            <div className="rounded-lg border border-rose-500/50 bg-rose-500/10 px-3 py-2 text-xs text-rose-300">
              {error}
            </div>
          )}
        </div>

        <div
          className={`flex justify-end gap-2 border-t px-4 py-3 ${
            isDark ? "border-zinc-800" : "border-zinc-200"
          }`}
        >
          <button
            type="button"
            onClick={onClose}
            className={`rounded-lg border px-3 py-1.5 text-xs ${
              isDark ? "border-zinc-700 hover:bg-zinc-800" : "border-zinc-300 hover:bg-zinc-100"
            }`}
          >
            Cancel
          </button>
          <button
            type="button"
            disabled={saving}
            onClick={() => void handleSave()}
            className="rounded-lg bg-indigo-600 px-3.5 py-1.5 text-xs font-medium text-white hover:bg-indigo-500 disabled:opacity-50"
          >
            {saving ? "Saving…" : "Save"}
          </button>
        </div>
      </div>
    </div>
  );
}

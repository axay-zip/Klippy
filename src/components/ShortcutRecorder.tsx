import { useEffect, useState } from "react";
import { Keyboard, X } from "lucide-react";

interface ShortcutRecorderProps {
  value: string;
  onChange: (shortcut: string) => void;
  isDark: boolean;
}

const MODIFIER_KEYS = new Set(["Control", "Shift", "Alt", "Meta"]);

function formatKeyName(key: string, code: string): string | null {
  if (MODIFIER_KEYS.has(key)) return null;
  if (code.startsWith("Key") && code.length === 4) return code.slice(3).toUpperCase();
  if (code.startsWith("Digit") && code.length === 6) return code.slice(5);
  if (key === " ") return "Space";
  if (key.length === 1) return key.toUpperCase();
  if (/^F([1-9]|1[0-2])$/.test(key)) return key;
  if (["Insert", "Home", "End", "PageUp", "PageDown"].includes(key)) return key;
  return null;
}

export function ShortcutRecorder({ value, onChange, isDark }: ShortcutRecorderProps) {
  const [recording, setRecording] = useState(false);

  useEffect(() => {
    if (!recording) return;

    const handleKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();

      if (e.key === "Escape") {
        setRecording(false);
        return;
      }

      const mainKey = formatKeyName(e.key, e.code);
      if (!mainKey) return;

      const parts: string[] = [];
      if (e.ctrlKey) parts.push("Ctrl");
      if (e.altKey) parts.push("Alt");
      if (e.shiftKey) parts.push("Shift");
      if (e.metaKey) parts.push("Super");

      if (parts.length === 0) {
        return;
      }
      parts.push(mainKey);
      onChange(parts.join("+"));
      setRecording(false);
    };

    window.addEventListener("keydown", handleKeyDown, true);
    return () => window.removeEventListener("keydown", handleKeyDown, true);
  }, [recording, onChange]);

  return (
    <div className="flex items-center gap-2">
      <button
        type="button"
        onClick={() => setRecording((r) => !r)}
        className={`flex flex-1 items-center justify-between rounded-lg border px-3 py-1.5 text-xs font-medium transition ${
          recording
            ? "border-indigo-500 bg-indigo-500/15 text-indigo-300"
            : isDark
              ? "border-zinc-700 bg-zinc-800 text-zinc-200 hover:border-zinc-600"
              : "border-zinc-300 bg-zinc-50 text-zinc-800 hover:border-zinc-400"
        }`}
      >
        <span className="flex items-center gap-2">
          <Keyboard className="h-3.5 w-3.5 text-indigo-400" />
          {recording
            ? "Press modifier + key (Esc to cancel)…"
            : value || "Disabled (Tray only)"}
        </span>
        <span className="text-[10px] text-zinc-400">{recording ? "Listening" : "Change"}</span>
      </button>
      {value && (
        <button
          type="button"
          onClick={() => {
            setRecording(false);
            onChange("");
          }}
          title="Disable global shortcut"
          className={`rounded-lg border p-1.5 text-xs ${
            isDark
              ? "border-zinc-700 text-zinc-400 hover:bg-zinc-800 hover:text-zinc-200"
              : "border-zinc-300 text-zinc-600 hover:bg-zinc-200"
          }`}
        >
          <X className="h-3.5 w-3.5" />
        </button>
      )}
    </div>
  );
}

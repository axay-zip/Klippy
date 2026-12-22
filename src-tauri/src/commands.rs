use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use parking_lot::Mutex;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_autostart::ManagerExt as AutostartManagerExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::clipboard::{write_payload_to_clipboard, SelfPasteGuard};
use crate::config::AppConfig;
use crate::crypto::KeySource;
use crate::db::{ClipDb, ClipKind, ClipSummary};
use crate::paste::{can_simulate_paste, simulate_paste_keystroke, PasteOutcome};
use crate::search::filter_and_rank;

const MAX_PREVIEW_DETAIL_BYTES: usize = 64 * 1024;
const FOCUS_RESTORE_DELAY: Duration = Duration::from_millis(120);

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpenMode {
    Hotkey,
    Tray,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStatus {
    pub config: AppConfig,
    pub key_source: KeySource,
    pub can_simulate_paste: bool,
    pub shortcut_error: Option<String>,
    pub open_mode: OpenMode,
    pub total_clips: usize,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipDetail {
    pub id: i64,
    pub kind: ClipKind,
    pub mime_type: String,
    pub text_content: Option<String>,
    pub image_data_url: Option<String>,
    pub truncated: bool,
    pub byte_size: usize,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectClipResult {
    pub outcome: String,
}

pub struct AppState {
    pub db: Arc<ClipDb>,
    pub config: Arc<Mutex<AppConfig>>,
    pub config_path: PathBuf,
    pub guard: Arc<SelfPasteGuard>,
    pub summaries_cache: Arc<Mutex<Vec<ClipSummary>>>,
    pub key_source: KeySource,
    pub shortcut_error: Mutex<Option<String>>,
    pub open_mode: Mutex<OpenMode>,
    pub watcher_shutdown: Mutex<Option<clipboard_rs::WatcherShutdown>>,
}

impl AppState {
    pub fn refresh_cache(&self) {
        if let Ok(list) = self.db.list_all_summaries() {
            *self.summaries_cache.lock() = list;
        }
    }
}

pub fn normalize_shortcut_for_tauri(input: &str) -> String {
    input
        .split('+')
        .map(|part| {
            let trimmed = part.trim();
            match trimmed.to_ascii_lowercase().as_str() {
                "win" | "windows" | "meta" | "cmd" | "command" => "Super",
                "ctrl" | "control" => "Ctrl",
                "cmdorctrl" | "commandorcontrol" => "CommandOrControl",
                "alt" | "option" => "Alt",
                "shift" => "Shift",
                _ => trimmed,
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

/// Hides the overlay and hands keyboard focus back to the previously active app.
pub fn hide_overlay_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.hide();
    }
    // Hiding only the window leaves Klippy as the active app on macOS, so a simulated
    // Cmd+V would be sent to Klippy itself.
    #[cfg(target_os = "macos")]
    let _ = app.hide();
}

pub fn show_overlay_window(app: &AppHandle, mode: OpenMode, open_settings: bool) {
    if let Some(state) = app.try_state::<AppState>() {
        *state.open_mode.lock() = mode;
    }
    #[cfg(target_os = "macos")]
    let _ = app.show();
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.center();
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    let _ = app.emit(
        "klippy://opened",
        serde_json::json!({
            "openMode": mode,
            "openSettings": open_settings,
        }),
    );
}

pub fn register_global_shortcut(app: &AppHandle, raw_shortcut: &str) -> Result<(), String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();

    let trimmed = raw_shortcut.trim();
    if trimmed.is_empty() {
        return Ok(());
    }

    let normalized = normalize_shortcut_for_tauri(trimmed);
    gs.on_shortcut(normalized.as_str(), |app_handle, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            if let Some(window) = app_handle.get_webview_window("main") {
                if window.is_visible().unwrap_or(false) {
                    hide_overlay_window(app_handle);
                    return;
                }
            }
            show_overlay_window(app_handle, OpenMode::Hotkey, false);
        }
    })
    .map_err(|e| format!("Could not register shortcut '{trimmed}': {e}"))
}

#[tauri::command]
pub fn get_app_status(state: State<'_, AppState>) -> AppStatus {
    let config = state.config.lock().clone();
    let shortcut_error = state.shortcut_error.lock().clone();
    let open_mode = *state.open_mode.lock();
    let total_clips = state.summaries_cache.lock().len();

    AppStatus {
        config,
        key_source: state.key_source,
        can_simulate_paste: can_simulate_paste(),
        shortcut_error,
        open_mode,
        total_clips,
    }
}

#[tauri::command]
pub fn list_clips(
    query: String,
    favorites_only: bool,
    limit: Option<usize>,
    state: State<'_, AppState>,
) -> Vec<ClipSummary> {
    let cache = state.summaries_cache.lock();
    filter_and_rank(&cache, &query, favorites_only, limit.unwrap_or(200))
}

#[tauri::command]
pub fn get_clip_thumbnail(id: i64, state: State<'_, AppState>) -> Result<Option<String>, String> {
    let bytes = state.db.get_thumbnail(id).map_err(|e| e.to_string())?;
    Ok(bytes.map(|b| format!("data:image/png;base64,{}", B64.encode(b))))
}

#[tauri::command]
pub fn get_clip_detail(id: i64, state: State<'_, AppState>) -> Result<ClipDetail, String> {
    let payload = state.db.get_payload(id).map_err(|e| e.to_string())?;
    let byte_size = payload.payload.len();

    match payload.kind {
        ClipKind::Image => {
            let data_url = format!("data:image/png;base64,{}", B64.encode(&*payload.payload));
            Ok(ClipDetail {
                id,
                kind: payload.kind,
                mime_type: payload.mime_type,
                text_content: None,
                image_data_url: Some(data_url),
                truncated: false,
                byte_size,
            })
        }
        _ => {
            let src_bytes = payload
                .plain_fallback
                .as_ref()
                .map_or(payload.payload.as_slice(), |v| v.as_slice());
            let truncated = src_bytes.len() > MAX_PREVIEW_DETAIL_BYTES;
            let slice = if truncated {
                &src_bytes[..MAX_PREVIEW_DETAIL_BYTES]
            } else {
                src_bytes
            };
            let text = String::from_utf8_lossy(slice).into_owned();
            let thumb_url = state
                .db
                .get_thumbnail(id)
                .ok()
                .flatten()
                .map(|b| format!("data:image/png;base64,{}", B64.encode(b)));
            Ok(ClipDetail {
                id,
                kind: payload.kind,
                mime_type: payload.mime_type,
                text_content: Some(text),
                image_data_url: thumb_url,
                truncated,
                byte_size,
            })
        }
    }
}

#[tauri::command(async)]
pub fn select_clip(
    id: i64,
    simulate_paste: bool,
    plain_only: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<SelectClipResult, String> {
    let payload = state.db.get_payload(id).map_err(|e| e.to_string())?;
    write_payload_to_clipboard(&payload, plain_only, &state.guard)?;
    hide_overlay_window(&app);

    if simulate_paste {
        // Wait here, off the main thread, so the event loop can finish handing focus back.
        std::thread::sleep(FOCUS_RESTORE_DELAY);
        // macOS only allows the keyboard-layout lookup behind key injection on the main thread.
        let (tx, rx) = std::sync::mpsc::channel();
        app.run_on_main_thread(move || {
            let _ = tx.send(simulate_paste_keystroke());
        })
        .map_err(|e| e.to_string())?;
        let outcome = rx
            .recv()
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let label = match outcome {
            PasteOutcome::Pasted => "pasted",
            PasteOutcome::CopiedFallback => "copied_fallback",
        };
        Ok(SelectClipResult {
            outcome: label.to_string(),
        })
    } else {
        Ok(SelectClipResult {
            outcome: "copied".to_string(),
        })
    }
}

#[tauri::command]
pub fn toggle_favorite(
    id: i64,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    let fav = state.db.toggle_favorite(id).map_err(|e| e.to_string())?;
    state.refresh_cache();
    crate::refresh_tray_menu(&app);
    Ok(fav)
}

#[tauri::command]
pub fn delete_clip(id: i64, app: AppHandle, state: State<'_, AppState>) -> Result<(), String> {
    state.db.delete_clip(id).map_err(|e| e.to_string())?;
    state.refresh_cache();
    crate::refresh_tray_menu(&app);
    Ok(())
}

#[tauri::command]
pub fn clear_non_favorites(app: AppHandle, state: State<'_, AppState>) -> Result<usize, String> {
    let count = state.db.clear_non_favorites().map_err(|e| e.to_string())?;
    state.refresh_cache();
    crate::refresh_tray_menu(&app);
    Ok(count)
}

#[tauri::command]
pub fn clear_all(app: AppHandle, state: State<'_, AppState>) -> Result<usize, String> {
    let count = state.db.clear_all().map_err(|e| e.to_string())?;
    state.refresh_cache();
    crate::refresh_tray_menu(&app);
    Ok(count)
}

#[tauri::command]
pub fn toggle_monitoring_paused(app: AppHandle, state: State<'_, AppState>) -> Result<bool, String> {
    let paused = {
        let mut cfg = state.config.lock();
        cfg.monitoring_paused = !cfg.monitoring_paused;
        cfg.save(&state.config_path).map_err(|e| e.to_string())?;
        cfg.monitoring_paused
    };
    crate::refresh_tray_menu(&app);
    let _ = app.emit("klippy://state-changed", ());
    Ok(paused)
}

#[tauri::command]
pub fn update_config(
    new_config: AppConfig,
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<AppStatus, String> {
    let prev_config = state.config.lock().clone();

    if new_config.custom_shortcut != prev_config.custom_shortcut {
        if let Err(err) = register_global_shortcut(&app, &new_config.custom_shortcut) {
            let _ = register_global_shortcut(&app, &prev_config.custom_shortcut);
            return Err(err);
        }
        *state.shortcut_error.lock() = None;
    }

    if new_config.autostart != prev_config.autostart {
        let autostart_mgr = app.autolaunch();
        let res = if new_config.autostart {
            autostart_mgr.enable()
        } else {
            autostart_mgr.disable()
        };
        if let Err(e) = res {
            return Err(format!("Failed to update Start at Login: {e}"));
        }
    }

    new_config
        .save(&state.config_path)
        .map_err(|e| format!("Failed to save config: {e}"))?;
    *state.config.lock() = new_config;

    crate::refresh_tray_menu(&app);
    let _ = app.emit("klippy://state-changed", ());
    Ok(get_app_status(state))
}

#[tauri::command]
pub fn hide_window(app: AppHandle) {
    hide_overlay_window(&app);
}

#[cfg(test)]
mod tests {
    use super::normalize_shortcut_for_tauri;

    #[test]
    fn normalizes_win_and_meta_shortcuts_to_super() {
        assert_eq!(normalize_shortcut_for_tauri("Win+Shift+C"), "Super+Shift+C");
        assert_eq!(normalize_shortcut_for_tauri("ctrl + alt + V"), "Ctrl+Alt+V");
    }
}

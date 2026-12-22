pub mod clipboard;
pub mod commands;
pub mod config;
pub mod crypto;
pub mod db;
pub mod paste;
pub mod search;

use parking_lot::Mutex;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::MacosLauncher;

use clipboard::{start_watcher, write_payload_to_clipboard, SelfPasteGuard};
use commands::{hide_overlay_window, register_global_shortcut, show_overlay_window, AppState, OpenMode};
use config::AppConfig;
use crypto::CryptoService;
use db::ClipDb;

const TRAY_ID: &str = "klippy-tray";

fn build_tray_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let open_item = MenuItem::with_id(app, "open_copy", "Open Klippy (Copy Mode)", true, None::<&str>)?;
    let open_favs = MenuItem::with_id(app, "open_favs", "Favorites", true, None::<&str>)?;

    let (paused, recent_items) = if let Some(state) = app.try_state::<AppState>() {
        let paused = state.config.lock().monitoring_paused;
        let cache = state.summaries_cache.lock();
        let top: Vec<(i64, String)> = cache
            .iter()
            .take(8)
            .map(|c| {
                let star = if c.is_favorite { "★ " } else { "" };
                let mut label: String = c.preview_text.chars().take(42).collect();
                if c.preview_text.chars().count() > 42 {
                    label.push('…');
                }
                (c.id, format!("{star}{label}"))
            })
            .collect();
        (paused, top)
    } else {
        (false, vec![])
    };

    let recent_sub = if recent_items.is_empty() {
        let empty = MenuItem::with_id(app, "recent_empty", "No clips yet", false, None::<&str>)?;
        Submenu::with_items(app, "Recent Clips (Click to Copy)", true, &[&empty])?
    } else {
        let mut items: Vec<MenuItem<tauri::Wry>> = Vec::with_capacity(recent_items.len());
        for (id, label) in recent_items {
            items.push(MenuItem::with_id(
                app,
                format!("clip_{id}"),
                label,
                true,
                None::<&str>,
            )?);
        }
        let refs: Vec<&dyn tauri::menu::IsMenuItem<tauri::Wry>> =
            items.iter().map(|i| i as &dyn tauri::menu::IsMenuItem<tauri::Wry>).collect();
        Submenu::with_items(app, "Recent Clips (Click to Copy)", true, &refs)?
    };

    let pause_label = if paused {
        "Resume Monitoring"
    } else {
        "Pause Monitoring"
    };
    let pause_item = MenuItem::with_id(app, "toggle_pause", pause_label, true, None::<&str>)?;
    let settings_item = MenuItem::with_id(app, "open_settings", "Settings…", true, None::<&str>)?;
    let clear_item = MenuItem::with_id(app, "clear_history", "Clear History (Keep Favorites)", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit Klippy", true, None::<&str>)?;

    let sep1 = PredefinedMenuItem::separator(app)?;
    let sep2 = PredefinedMenuItem::separator(app)?;

    Menu::with_items(
        app,
        &[
            &open_item,
            &open_favs,
            &recent_sub,
            &sep1,
            &pause_item,
            &settings_item,
            &clear_item,
            &sep2,
            &quit_item,
        ],
    )
}

pub fn refresh_tray_menu(app: &AppHandle) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(menu) = build_tray_menu(app) {
            let _ = tray.set_menu(Some(menu));
        }
    }
}

fn handle_tray_menu_event(app: &AppHandle, id: &str) {
    if let Some(raw_id) = id.strip_prefix("clip_") {
        if let Ok(clip_id) = raw_id.parse::<i64>() {
            if let Some(state) = app.try_state::<AppState>() {
                if let Ok(payload) = state.db.get_payload(clip_id) {
                    let _ = write_payload_to_clipboard(&payload, false, &state.guard);
                }
            }
        }
        return;
    }

    match id {
        "open_copy" => show_overlay_window(app, OpenMode::Tray, false),
        "open_favs" => {
            show_overlay_window(app, OpenMode::Tray, false);
            let _ = app.emit("klippy://favorites-only", true);
        }
        "open_settings" => show_overlay_window(app, OpenMode::Tray, true),
        "toggle_pause" => {
            if let Some(state) = app.try_state::<AppState>() {
                {
                    let mut cfg = state.config.lock();
                    cfg.monitoring_paused = !cfg.monitoring_paused;
                    let _ = cfg.save(&state.config_path);
                }
                refresh_tray_menu(app);
                let _ = app.emit("klippy://state-changed", ());
            }
        }
        "clear_history" => {
            if let Some(state) = app.try_state::<AppState>() {
                let _ = state.db.clear_non_favorites();
                state.refresh_cache();
                refresh_tray_menu(app);
                let _ = app.emit("klippy://clips-updated", ());
            }
        }
        "quit" => {
            if let Some(state) = app.try_state::<AppState>() {
                if let Some(shutdown) = state.watcher_shutdown.lock().take() {
                    shutdown.stop();
                }
            }
            app.exit(0);
        }
        _ => {}
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_overlay_window(app, OpenMode::Tray, false);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--silent"]),
        ))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            // Menu bar app: no Dock icon.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let app_handle = app.handle().clone();
            let data_dir = std::env::var_os("KLIPPY_DATA_DIR")
                .filter(|v| !v.is_empty())
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| {
                    app.path()
                        .app_data_dir()
                        .expect("failed to resolve app data dir")
                });
            let config_dir = std::env::var_os("KLIPPY_CONFIG_DIR")
                .filter(|v| !v.is_empty())
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| {
                    app.path()
                        .app_config_dir()
                        .expect("failed to resolve app config dir")
                });

            let keyring_service = std::env::var("KLIPPY_KEYRING_SERVICE")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| "com.klippy.clipboard".to_string());
            let keyring_account = std::env::var("KLIPPY_KEYRING_ACCOUNT")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| "master-key".to_string());

            let config_path = config_dir.join("config.json");
            let db_path = data_dir.join("clips.db");
            let fallback_key_path = data_dir.join("master.key");

            let cfg = AppConfig::load_or_default(&config_path);
            let (crypto_svc, key_source) = CryptoService::load_or_create(
                &keyring_service,
                &keyring_account,
                Some(&fallback_key_path),
            )
            .expect("failed to initialize encryption key");

            let crypto = Arc::new(crypto_svc);
            let db = Arc::new(ClipDb::open(&db_path, crypto).expect("failed to open encrypted DB"));
            let initial_summaries = db.list_all_summaries().unwrap_or_default();

            let guard = Arc::new(SelfPasteGuard::new());
            let config_arc = Arc::new(Mutex::new(cfg.clone()));
            let cache_arc = Arc::new(Mutex::new(initial_summaries));

            let watcher_db = Arc::clone(&db);
            let watcher_cache = Arc::clone(&cache_arc);
            let watcher_app = app_handle.clone();
            let shutdown = start_watcher(
                Arc::clone(&db),
                Arc::clone(&config_arc),
                Arc::clone(&guard),
                move || {
                    if let Ok(list) = watcher_db.list_all_summaries() {
                        *watcher_cache.lock() = list;
                    }
                    refresh_tray_menu(&watcher_app);
                    let _ = watcher_app.emit("klippy://clips-updated", ());
                },
            );

            let shortcut_err = register_global_shortcut(&app_handle, &cfg.custom_shortcut).err();

            app.manage(AppState {
                db,
                config: config_arc,
                config_path,
                guard,
                summaries_cache: cache_arc,
                key_source,
                shortcut_error: Mutex::new(shortcut_err),
                open_mode: Mutex::new(OpenMode::Tray),
                watcher_shutdown: Mutex::new(shutdown),
            });

            let menu = build_tray_menu(&app_handle)?;
            let mut tray_builder = TrayIconBuilder::with_id(TRAY_ID)
                .menu(&menu)
                .tooltip("Klippy — Offline Encrypted Clipboard")
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| {
                    handle_tray_menu_event(app, event.id().as_ref());
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app.get_webview_window("main") {
                            if window.is_visible().unwrap_or(false) {
                                hide_overlay_window(app);
                                return;
                            }
                        }
                        show_overlay_window(app, OpenMode::Tray, false);
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                tray_builder = tray_builder.icon(icon.clone());
            }

            tray_builder.build(app)?;

            if let Some(main_win) = app.get_webview_window("main") {
                let close_app = app_handle.clone();
                main_win.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        api.prevent_close();
                        hide_overlay_window(&close_app);
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_status,
            commands::list_clips,
            commands::get_clip_thumbnail,
            commands::get_clip_detail,
            commands::select_clip,
            commands::toggle_favorite,
            commands::delete_clip,
            commands::clear_non_favorites,
            commands::clear_all,
            commands::toggle_monitoring_paused,
            commands::update_config,
            commands::hide_window,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Klippy");
}

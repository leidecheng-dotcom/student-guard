//! StudentGuard 应用装配。
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]
mod commands;
mod engine;
mod platform;
mod state;

use state::AppState;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

fn show_main(app: &tauri::AppHandle) {
    // 每次打开管理面板都重置解锁会话：须重新输入监护人密码，防止他人趁已解锁面板随意改配置。
    app.state::<AppState>().set_unlocked(false);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.set_focus();
        let _ = w.center();
    }
    let _ = app.emit("guard://show-panel", ());
}

/// 平台层无头自检（供 CLI 与命令复用）。
pub fn selftest_json() -> serde_json::Value {
    use guard_core::platform::{ProcessLister, ScreenCapturer};
    let procs = platform::SysProcessLister.list();
    let shot = platform::XcapCapturer.capture_jpeg();
    let urls = platform::collect_urls();
    let active = platform::active_window();
    serde_json::json!({
        "process_count": procs.len(),
        "sample_processes": procs.iter().take(5).map(|p| p.name.clone()).collect::<Vec<_>>(),
        "screenshot_bytes": shot.map(|b| b.len()).unwrap_or(0),
        "url_count": urls.len(),
        "sample_urls": urls.iter().take(3).map(|u| u.url.clone()).collect::<Vec<_>>(),
        "active_window": active,
        "afk_seconds": platform::afk_seconds(),
    })
}

fn build_tray(app: &tauri::App) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "打开管理面板", true, None::<&str>)?;
    let student = MenuItem::with_id(app, "student", "回到学生模式", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出 StudentGuard", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &student, &quit])?;
    let mut tray = TrayIconBuilder::with_id("main")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .tooltip("StudentGuard 学生模式管控");
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.on_menu_event(|app, event| match event.id().as_ref() {
        "show" => show_main(app),
        "student" => {
            let st = app.state::<AppState>();
            if let Ok(mut cfg) = st
                .store
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .load_config()
            {
                cfg.mode = "student".into();
                let _ = st
                    .store
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .save_config(&cfg);
                *st.config.lock().unwrap_or_else(|e| e.into_inner()) = cfg;
            }
            st.set_unlocked(false);
        }
        // 学生模式禁止直接退出（防绕过）；仅家长模式可退出。
        "quit" => {
            if app.state::<AppState>().snapshot_config().mode == "student" {
                show_main(app);
            } else {
                app.exit(0);
            }
        }
        _ => {}
    })
    .on_tray_icon_event(|tray, event| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = event
        {
            show_main(tray.app_handle());
        }
    })
    .build(app)?;
    Ok(())
}

/// 运行应用。headless=true 时守护只记录不执行强制动作。
pub fn run(headless: bool) {
    let shortcut = Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyB);
    let sc = shortcut;
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, pressed, event| {
                    if pressed == &sc && event.state() == ShortcutState::Pressed {
                        show_main(app);
                    }
                })
                .build(),
        )
        .setup(move |app| {
            let handle = app.handle().clone();
            let dir = app.path().app_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let shots = dir.join("screenshots");
            std::fs::create_dir_all(&shots)?;
            let db = dir.join("studentguard.db");
            let store = guard_store::Store::open(&db.to_string_lossy())
                .map_err(|e| Box::<dyn std::error::Error>::from(e.to_string()))?;
            app.manage(AppState::new(store, shots, headless));
            build_tray(app)?;
            // 开机默认模式 + 自启 + 托盘可见性落地。
            {
                let st = app.state::<AppState>();
                let mut cfg = st.snapshot_config();
                cfg.mode = cfg.boot_mode.clone();
                let _ = st
                    .store
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .save_config(&cfg);
                *st.config.lock().unwrap_or_else(|e| e.into_inner()) = cfg.clone();
                use tauri_plugin_autostart::ManagerExt;
                if cfg.autostart {
                    let _ = app.autolaunch().enable();
                } else {
                    let _ = app.autolaunch().disable();
                }
                if let Some(tray) = app.tray_by_id("main") {
                    let _ = tray.set_visible(!cfg.hide_tray);
                }
            }
            let _ = app.global_shortcut().register(shortcut);
            engine::spawn(handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            // 主窗关闭转隐藏（守护常驻），防止学生关窗绕过。
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                    // 面板隐藏即锁定会话，下次打开须重新验证密码。
                    window.app_handle().state::<AppState>().set_unlocked(false);
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_config,
            commands::set_config,
            commands::has_password,
            commands::auth_check,
            commands::auth_set,
            commands::list_processes,
            commands::list_rules,
            commands::upsert_rule,
            commands::delete_rule,
            commands::list_urls,
            commands::list_shots,
            commands::list_events,
            commands::list_usage,
            commands::get_usage_minutes,
            commands::export_urls,
            commands::selftest,
            commands::get_status,
            commands::get_version,
            commands::set_mode,
            commands::set_session,
            commands::clear_session,
            commands::set_paused,
            commands::lock_session,
            commands::clear_urls,
            commands::clear_shots,
            commands::save_shot,
            commands::get_active_app,
        ])
        .run(tauri::generate_context!())
        .expect("error while running StudentGuard");
}

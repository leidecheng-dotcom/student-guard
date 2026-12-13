//! 守护引擎：后台 tick 循环，编排进程管控/调度/截屏/网址采集/防篡改。
#![allow(clippy::missing_panics_doc)]
use crate::platform::{self, OsActions, SysKiller, SysProcessLister, XcapCapturer};
use crate::state::AppState;
use guard_core::platform::{ProcessKiller, ProcessLister, ScreenCapturer, SystemActions};
use guard_core::rules::{evaluate, is_protected, matches_key, student_blocked, Verdict};
use guard_core::scheduler::Action;
use std::collections::HashSet;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

const TICK: Duration = Duration::from_secs(2);

/// 启动守护线程。
pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(TICK);
        if let Err(e) = tick(&app) {
            eprintln!("guard tick error: {e}");
        }
    });
}

fn tick(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<AppState>();
    let mut cfg = state.snapshot_config();
    let headless = state.headless;
    let now = chrono::Local::now();

    // 计时冻结：暂停或家长模式期间，单次倒计时暂停。进入冻结记录锚点；
    // 离开冻结时把冻结时长补回 session_end_ts（重启安全，仅切换时写一次库）。
    let frozen = cfg.paused || cfg.mode == "parent";
    let frozen_ref = {
        let mut fa = state.frozen_since.lock().unwrap_or_else(|e| e.into_inner());
        if frozen {
            if fa.is_none() {
                *fa = Some(now);
            }
            *fa
        } else {
            let start = fa.take();
            drop(fa);
            if let Some(start) = start {
                let lost = (now - start).num_seconds().max(0);
                if cfg.session_end_ts > 0 && lost > 0 {
                    cfg.session_end_ts += lost;
                    if let Ok(store) = state.store.lock() {
                        let _ = store.save_config(&cfg);
                    }
                    *state.config.lock().unwrap_or_else(|e| e.into_inner()) = cfg.clone();
                }
            }
            None
        }
    };
    // 冻结期间用锚点计算剩余（保持不变）；正常计时用当前时刻。
    let session_remaining_sec = if cfg.session_end_ts > 0 {
        let ref_now = frozen_ref.unwrap_or(now);
        Some((cfg.session_end_ts - ref_now.timestamp()).max(0))
    } else {
        None
    };

    let used = state
        .scheduler
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .used_minutes();
    let _ = app.emit(
        "guard://status",
        serde_json::json!({
            "mode": cfg.mode,
            "used_minutes": used,
            "remaining_minutes": guard_core::remaining_minutes(&cfg, used),
            "session_remaining_sec": session_remaining_sec,
        }),
    );

    // 网址实时阻断：学生+启用过滤时同步 hosts sinkhole；家长/关闭时清除托管段。
    {
        let domains: Vec<String> = if cfg.mode == "student" && cfg.enforce_url_filter {
            cfg.url_blacklist
                .iter()
                .filter_map(|e| platform::extract_domain(e))
                .collect()
        } else {
            Vec::new()
        };
        let sig = domains.join(",");
        let mut hs = state.hosts_sig.lock().unwrap_or_else(|e| e.into_inner());
        if *hs != sig && platform::apply_hosts_blocklist(&domains) {
            *hs = sig;
            let _ = state
                .store
                .lock()
                .unwrap()
                .insert_event("hosts", "sync", "网址实时阻断同步");
        }
    }

    // 家长模式：暂停管控与监控，隐藏 HUD/锁屏/倒计时，重置关机与缓冲标记，恢复声音。
    if cfg.mode == "parent" {
        hide_hud(app);
        hide_lock(app);
        hide_countdown(app);
        *state
            .shutdown_sent
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = false;
        *state
            .lock_warn_start
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = None;
        *state.lock_active.lock().unwrap_or_else(|e| e.into_inner()) = false;
        state.reconcile_mute();
        return Ok(());
    }
    // 手动暂停：全屏遮挡 + 停止计时（不调度）；遮挡罩显示剩余时间与「继续」按钮，静音由 reconcile 处理。
    if cfg.paused {
        hide_hud(app);
        hide_lock(app);
        hide_countdown(app);
        *state.lock_active.lock().unwrap_or_else(|e| e.into_inner()) = false;
        state.reconcile_mute();
        if !headless {
            show_pause(app);
        }
        return Ok(());
    }
    hide_pause(app);
    if !headless {
        show_hud(app);
    }

    // 禁止时段断网（opt-in，仅状态翻转时切换网卡）。
    if cfg.disconnect_network && !headless {
        let allowed = guard_core::allowed_now(&cfg, &now);
        let mut nd = state.net_disabled.lock().unwrap_or_else(|e| e.into_inner());
        if !allowed && !*nd && platform::set_network(false) {
            *nd = true;
            let _ = state
                .store
                .lock()
                .unwrap()
                .insert_event("net", "disable", "禁止时段断网");
        } else if allowed && *nd && platform::set_network(true) {
            *nd = false;
            let _ = state
                .store
                .lock()
                .unwrap()
                .insert_event("net", "enable", "恢复网络");
        }
    }

    enforce_processes(app, &state, &cfg, headless);

    let decision = state.scheduler.lock().unwrap().tick(&cfg, now);
    let _ = app.emit("guard://decision", &decision);
    let mut locked_now = false;
    match decision.action {
        Action::Lock => {
            if !headless {
                let warn_sec = cfg.lock_warn_sec;
                let elapsed = {
                    let mut start = state
                        .lock_warn_start
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    if start.is_none() {
                        *start = Some(Instant::now());
                    }
                    start.unwrap().elapsed().as_secs()
                };
                if elapsed < warn_sec {
                    // 缓冲倒计时：屏幕中央大字提醒，点击穿透，学生仍可保存/操作；暂不锁屏。
                    hide_lock(app);
                    show_countdown(app, warn_sec - elapsed, &decision.reason);
                } else {
                    // 缓冲结束 → 正式锁屏（锁屏后静音）。
                    hide_countdown(app);
                    show_lock(app, &decision.reason, decision.break_remaining_sec);
                    locked_now = true;
                }
            }
        }
        Action::Shutdown => {
            // 仅触发一次，避免每 tick 重复发关机命令。
            let mut sent = state
                .shutdown_sent
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if !*sent && !headless {
                *sent = true;
                OsActions.shutdown(60);
                let _ = state
                    .store
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert_event("shutdown", "system", &decision.reason);
            }
        }
        Action::Allow => {
            *state
                .shutdown_sent
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = false;
            *state
                .lock_warn_start
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = None;
            if !headless {
                hide_countdown(app);
                hide_lock(app);
            }
        }
    }
    // 锁屏状态收敛：正式锁屏→静音；解除（允许/缓冲/家长/暂停）→按暂停状态决定是否恢复。
    *state.lock_active.lock().unwrap_or_else(|e| e.into_inner()) = locked_now;
    state.reconcile_mute();

    record_usage(app, &state);
    maybe_screenshot(app, &state, &cfg);
    maybe_urls(app, &state, &cfg);
    Ok(())
}

fn enforce_processes(
    app: &AppHandle,
    state: &AppState,
    cfg: &guard_core::types::Config,
    headless: bool,
) {
    if !cfg.enforce_whitelist && !cfg.enforce_denylist {
        // 即使未启用白/黑名单，学生模式仍须防篡改阻断管理工具。
    }
    let procs = SysProcessLister.list();
    let own_session = platform::own_session_id();
    let present: HashSet<u32> = procs.iter().map(|p| p.pid).collect();
    let mut grace = state.grace.lock().unwrap_or_else(|e| e.into_inner());
    grace.retain(|pid, _| present.contains(pid));
    for p in &procs {
        // 仅管控与守护同会话的进程，避免误杀系统/会话0/远程管理进程。
        if let (Some(own), Some(sess)) = (own_session, p.session_id) {
            if sess != own {
                continue;
            }
        }
        if is_protected(&p.name) {
            continue;
        }
        // 防篡改：管理/卸载/结束工具一律阻断（不受白名单豁免）。
        if student_blocked(&p.name) {
            if !headless {
                SysKiller.kill(p.pid);
            }
            let _ = state
                .store
                .lock()
                .unwrap()
                .insert_event("block", &p.name, "学生模式防篡改");
            let _ = app.emit(
                "guard://kill",
                serde_json::json!({"name": p.name, "pid": p.pid, "kind": "block"}),
            );
            grace.remove(&p.pid);
            continue;
        }
        if !cfg.enforce_whitelist && !cfg.enforce_denylist {
            continue;
        }
        let whitelisted = cfg
            .whitelist
            .iter()
            .any(|k| matches_key(k, &p.name, p.path.as_deref()));
        let elapsed = grace.get(&p.pid).map_or(0, |t| t.elapsed().as_secs());
        let verdict = evaluate(cfg, &p.name, p.path.as_deref(), elapsed);
        if verdict == Verdict::Kill {
            if !headless {
                SysKiller.kill(p.pid);
            }
            let reason = if cfg.enforce_whitelist {
                "非白名单"
            } else {
                "黑名单"
            };
            let _ = state
                .store
                .lock()
                .unwrap()
                .insert_event("kill", &p.name, reason);
            grace.remove(&p.pid);
            let _ = app.emit(
                "guard://kill",
                serde_json::json!({"name": p.name, "pid": p.pid, "kind": "kill"}),
            );
        } else if cfg.enforce_whitelist && !whitelisted {
            grace.entry(p.pid).or_insert_with(Instant::now);
        } else {
            grace.remove(&p.pid);
        }
    }
}

fn record_usage(app: &AppHandle, state: &AppState) {
    // 不剔除 AFK：看电影等无键鼠输入也算使用（暂停由 paused 状态停止）。
    if let Some((app_name, title)) = platform::active_window() {
        let _ = state
            .store
            .lock()
            .unwrap()
            .insert_usage(&app_name, &title, TICK.as_secs(), false);
        let _ = app.emit(
            "guard://usage",
            serde_json::json!({"app": app_name, "title": title}),
        );
    }
}

fn maybe_screenshot(app: &AppHandle, state: &AppState, cfg: &guard_core::types::Config) {
    if !cfg.screenshot_enabled {
        return;
    }
    let interval = cfg.screenshot_interval_sec.max(10);
    let mut last = state.last_shot.lock().unwrap_or_else(|e| e.into_inner());
    if last.is_some_and(|t| t.elapsed().as_secs() < interval) {
        return;
    }
    *last = Some(Instant::now());
    drop(last);
    if let Some(jpeg) = XcapCapturer.capture_jpeg() {
        let ts = chrono::Utc::now().timestamp();
        let path = state.shots_dir.join(format!("sg-{ts}.jpg"));
        if std::fs::write(&path, &jpeg).is_ok() {
            let (w, h) = platform::primary_screen_size();
            let _ = state
                .store
                .lock()
                .unwrap()
                .insert_shot(&path.to_string_lossy(), w, h);
            let _ = app.emit(
                "guard://screenshot",
                serde_json::json!({"path": path.to_string_lossy()}),
            );
        }
    }
}

fn maybe_urls(app: &AppHandle, state: &AppState, cfg: &guard_core::types::Config) {
    if !cfg.url_log_enabled {
        return;
    }
    let mut last = state.last_url.lock().unwrap_or_else(|e| e.into_inner());
    if last.is_some_and(|t| t.elapsed().as_secs() < cfg.url_log_interval_sec.max(10)) {
        return;
    }
    *last = Some(Instant::now());
    drop(last);
    let visits = platform::collect_urls();
    let store = state.store.lock().unwrap_or_else(|e| e.into_inner());
    let mut added = 0;
    for v in visits {
        let blocked = guard_core::url_blocked(cfg, &v.url, &v.title);
        if store
            .insert_url(v.ts, &v.url, &v.title, &v.browser, blocked)
            .unwrap_or(false)
        {
            added += 1;
        }
    }
    drop(store);
    if added > 0 {
        let _ = app.emit("guard://urls", serde_json::json!({"added": added}));
    }
}

// WebView2 窗口创建/销毁必须在主线程；守护线程经 run_on_main_thread  marshalling，
// 避免跨线程操作 WebView2 导致崩溃/无响应（托盘切换模式时的崩溃根因）。
fn show_lock(app: &AppHandle, reason: &str, break_remaining_sec: u32) {
    let app2 = app.clone();
    let reason = reason.to_string();
    let _ = app.run_on_main_thread(move || {
        if app2.get_webview_window("lock").is_none() {
            if let Ok(w) =
                WebviewWindowBuilder::new(&app2, "lock", WebviewUrl::App("index.html#lock".into()))
                    .title("StudentGuard 锁定")
                    .fullscreen(true)
                    .always_on_top(true)
                    .decorations(false)
                    .skip_taskbar(true)
                    .closable(false)
                    .resizable(false)
                    .build()
            {
                let _ = w.set_visible_on_all_workspaces(true);
            }
        }
        let _ = app2.emit_to(
            "lock",
            "guard://lock-info",
            serde_json::json!({"reason": reason, "breakRemainingSec": break_remaining_sec}),
        );
    });
}

fn hide_lock(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(w) = app2.get_webview_window("lock") {
            let _ = w.close();
        }
    });
}

/// 锁屏前缓冲倒计时：全屏透明、点击穿透、置顶，屏幕中央超级大字；学生仍可继续操作。
fn show_countdown(app: &AppHandle, left: u64, reason: &str) {
    let app2 = app.clone();
    let reason = reason.to_string();
    let _ = app.run_on_main_thread(move || {
        if app2.get_webview_window("countdown").is_none() {
            let (sw, sh) = crate::platform::primary_screen_size();
            if let Ok(w) = WebviewWindowBuilder::new(
                &app2,
                "countdown",
                WebviewUrl::App("index.html#countdown".into()),
            )
            .inner_size(f64::from(sw), f64::from(sh))
            .position(0.0, 0.0)
            .transparent(true)
            .always_on_top(true)
            .decorations(false)
            .skip_taskbar(true)
            .closable(false)
            .resizable(false)
            .focused(false)
            .build()
            {
                let _ = w.set_ignore_cursor_events(true);
                let _ = w.set_visible_on_all_workspaces(true);
            }
        }
        let _ = app2.emit_to(
            "countdown",
            "guard://countdown",
            serde_json::json!({"left": left, "reason": reason}),
        );
    });
}

fn hide_countdown(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(w) = app2.get_webview_window("countdown") {
            let _ = w.close();
        }
    });
}

/// 手动暂停遮挡罩：全屏不透明、置顶，显示剩余时间与「继续」按钮（可点击恢复）。
fn show_pause(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if app2.get_webview_window("pause").is_none() {
            if let Ok(w) = WebviewWindowBuilder::new(
                &app2,
                "pause",
                WebviewUrl::App("index.html#pause".into()),
            )
            .title("StudentGuard 已暂停")
            .fullscreen(true)
            .always_on_top(true)
            .decorations(false)
            .skip_taskbar(true)
            .closable(false)
            .resizable(false)
            .build()
            {
                let _ = w.set_visible_on_all_workspaces(true);
            }
        }
    });
}

fn hide_pause(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(w) = app2.get_webview_window("pause") {
            let _ = w.close();
        }
    });
}

/// 学生模式顶部居中剩余时间 HUD：半透明底、文字突出、置顶、点击穿透，醒目但不遮挡。
fn show_hud(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if app2.get_webview_window("hud").is_none() {
            let (sw, _) = crate::platform::primary_screen_size();
            let x = ((i64::from(sw) - 280) / 2).max(0);
            // HUD 含「停止」按钮，需可点击（不再点击穿透）。
            let _ =
                WebviewWindowBuilder::new(&app2, "hud", WebviewUrl::App("index.html#hud".into()))
                    .inner_size(280.0, 40.0)
                    .position(x as f64, 6.0)
                    .decorations(false)
                    .transparent(true)
                    .always_on_top(true)
                    .skip_taskbar(true)
                    .closable(false)
                    .resizable(false)
                    .focused(false)
                    .build();
        }
    });
}

fn hide_hud(app: &AppHandle) {
    let app2 = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Some(w) = app2.get_webview_window("hud") {
            let _ = w.close();
        }
    });
}

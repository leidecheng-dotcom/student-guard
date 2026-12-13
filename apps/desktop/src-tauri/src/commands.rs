//! Tauri IPC 命令。所有配置修改与敏感读取须先通过监护人密码解锁（require_unlocked）。
#![allow(clippy::needless_pass_by_value)]
use crate::platform;
use crate::state::AppState;
use guard_core::types::{AppRule, Config};
use guard_store::{EnforceEvent, ShotRecord, UrlRecord, UsageRecord};
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub struct ProcDto {
    pub pid: u32,
    pub name: String,
    pub path: Option<String>,
}

#[derive(Serialize)]
pub struct StatusDto {
    pub mode: String,
    pub used_minutes: u32,
    pub remaining_minutes: Option<u32>,
    pub session_remaining_sec: Option<i64>,
}

#[derive(Serialize)]
pub struct VersionDto {
    pub version: String,
    pub build_time: String,
}

/// 版本号 + 构建时间（到分钟），便于识别构建与升级比对。无需密码。
#[tauri::command]
pub fn get_version() -> VersionDto {
    VersionDto {
        version: env!("CARGO_PKG_VERSION").to_string(),
        build_time: env!("BUILD_TIMESTAMP").to_string(),
    }
}

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

// ---- 无需密码 ----
#[tauri::command]
pub fn get_status(state: State<AppState>) -> StatusDto {
    let cfg = state.snapshot_config();
    let used = state
        .scheduler
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .used_minutes();
    // 单次剩余与广播一致：暂停/家长期间按冻结锚点，剩余保持不变。
    let now = chrono::Local::now();
    let frozen_ref = *state.frozen_since.lock().unwrap_or_else(|e| e.into_inner());
    let session_remaining_sec = if cfg.session_end_ts > 0 {
        let ref_now = frozen_ref.unwrap_or(now);
        Some((cfg.session_end_ts - ref_now.timestamp()).max(0))
    } else {
        None
    };
    StatusDto {
        mode: cfg.mode.clone(),
        used_minutes: used,
        remaining_minutes: guard_core::remaining_minutes(&cfg, used),
        session_remaining_sec,
    }
}

#[tauri::command]
pub fn has_password(state: State<AppState>) -> Result<bool, String> {
    state
        .store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .has_password()
        .map_err(err)
}

#[tauri::command]
pub fn auth_check(state: State<AppState>, password: String) -> Result<bool, String> {
    let ok = state
        .store
        .lock()
        .unwrap()
        .check_password(&password)
        .map_err(err)?;
    if ok {
        state.set_unlocked(true);
    }
    Ok(ok)
}

#[tauri::command]
pub fn lock_session(state: State<AppState>) {
    state.set_unlocked(false);
}

// ---- 需密码解锁 ----
#[tauri::command]
pub fn get_config(state: State<AppState>) -> Result<Config, String> {
    state.require_unlocked()?;
    Ok(state.snapshot_config())
}

#[tauri::command]
pub fn set_config(
    state: State<AppState>,
    app: tauri::AppHandle,
    mut cfg: Config,
) -> Result<Config, String> {
    state.require_unlocked()?;
    let store = state.store.lock().unwrap_or_else(|e| e.into_inner());
    let old = store.load_config().map_err(err)?;
    cfg.password_hash = old.password_hash;
    store.save_config(&cfg).map_err(err)?;
    *state.config.lock().unwrap_or_else(|e| e.into_inner()) = cfg.clone();
    drop(store);
    // 配置落地生效：自启 + 托盘可见性。
    use tauri_plugin_autostart::ManagerExt;
    if cfg.autostart {
        let _ = app.autolaunch().enable();
    } else {
        let _ = app.autolaunch().disable();
    }
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_visible(!cfg.hide_tray);
    }
    Ok(cfg)
}

#[tauri::command]
pub fn set_mode(state: State<AppState>, mode: String) -> Result<Config, String> {
    state.require_unlocked()?;
    let mut cfg = state.snapshot_config();
    cfg.mode = if mode == "parent" {
        "parent".into()
    } else {
        "student".into()
    };
    let store = state.store.lock().unwrap_or_else(|e| e.into_inner());
    store.save_config(&cfg).map_err(err)?;
    *state.config.lock().unwrap_or_else(|e| e.into_inner()) = cfg.clone();
    // 回到学生模式立即上锁，防止借已解锁会话改配置。
    if cfg.mode == "student" {
        state.set_unlocked(false);
    }
    Ok(cfg)
}

/// 开始单次使用（临时场景）：家长设定分钟数，到点锁定（含缓冲倒计时）。
#[tauri::command]
pub fn set_session(state: State<AppState>, minutes: u32) -> Result<Config, String> {
    state.require_unlocked()?;
    let mut cfg = state.snapshot_config();
    let mins = i64::from(minutes.max(1));
    cfg.session_end_ts = chrono::Local::now().timestamp() + mins * 60;
    let store = state.store.lock().unwrap_or_else(|e| e.into_inner());
    store.save_config(&cfg).map_err(err)?;
    let _ = store.insert_event("session", "start", &format!("单次使用 {mins} 分钟"));
    *state.config.lock().unwrap_or_else(|e| e.into_inner()) = cfg.clone();
    drop(store);
    // 重置锁屏缓冲，新会话从头计时。
    *state
        .lock_warn_start
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
    // 重设单次截止时间后清空冻结锚点，避免用旧的暂停/家长锚点把会话起点前的
    // 冻结时长误补进 deadline（否则单次时长被悄悄放大）。下一 tick 会按当前态重新锚定。
    *state.frozen_since.lock().unwrap_or_else(|e| e.into_inner()) = None;
    Ok(cfg)
}

/// 取消单次使用：清除结束时间戳，解除因单次到期的锁定。
#[tauri::command]
pub fn clear_session(state: State<AppState>) -> Result<Config, String> {
    state.require_unlocked()?;
    let mut cfg = state.snapshot_config();
    cfg.session_end_ts = 0;
    let store = state.store.lock().unwrap_or_else(|e| e.into_inner());
    store.save_config(&cfg).map_err(err)?;
    let _ = store.insert_event("session", "clear", "取消单次使用");
    *state.config.lock().unwrap_or_else(|e| e.into_inner()) = cfg.clone();
    drop(store);
    *state
        .lock_warn_start
        .lock()
        .unwrap_or_else(|e| e.into_inner()) = None;
    // 取消会话同样清空冻结锚点，避免残留锚点影响后续会话计时。
    *state.frozen_since.lock().unwrap_or_else(|e| e.into_inner()) = None;
    Ok(cfg)
}

/// 手动暂停/继续（顶部停止按钮）：暂停=全屏遮挡+停计时+静音；继续=解遮挡+恢复计时+恢复声音。
/// 学生自助休息控制，无需密码（暂停期间屏幕被遮挡无法使用，不存在绕过计时）。
#[tauri::command]
pub fn set_paused(state: State<AppState>, paused: bool) -> Result<Config, String> {
    let mut cfg = state.snapshot_config();
    cfg.paused = paused;
    let store = state.store.lock().unwrap_or_else(|e| e.into_inner());
    store.save_config(&cfg).map_err(err)?;
    let _ = store.insert_event(
        "pause",
        if paused { "stop" } else { "resume" },
        if paused {
            "手动暂停"
        } else {
            "继续使用"
        },
    );
    *state.config.lock().unwrap_or_else(|e| e.into_inner()) = cfg.clone();
    drop(store);
    // 静音/恢复声音：与锁屏共用收敛逻辑（锁屏或暂停任一即静音，均解除才恢复）。
    state.reconcile_mute();
    Ok(cfg)
}

#[tauri::command]
pub fn auth_set(state: State<AppState>, password: String) -> Result<(), String> {
    // 已有密码时须先解锁；首启无密码允许设置（bootstrap）。
    if state
        .store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .has_password()
        .map_err(err)?
    {
        state.require_unlocked()?;
    }
    let store = state.store.lock().unwrap_or_else(|e| e.into_inner());
    store.set_password(&password).map_err(err)?;
    *state.config.lock().unwrap_or_else(|e| e.into_inner()) = store.load_config().map_err(err)?;
    state.set_unlocked(true);
    Ok(())
}

#[tauri::command]
pub fn list_processes(state: State<AppState>) -> Result<Vec<ProcDto>, String> {
    state.require_unlocked()?;
    use guard_core::platform::ProcessLister;
    Ok(platform::SysProcessLister
        .list()
        .into_iter()
        .map(|p| ProcDto {
            pid: p.pid,
            name: p.name,
            path: p.path,
        })
        .collect())
}

#[tauri::command]
pub fn list_rules(state: State<AppState>) -> Result<Vec<AppRule>, String> {
    state.require_unlocked()?;
    state
        .store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .list_rules()
        .map_err(err)
}

#[tauri::command]
pub fn upsert_rule(state: State<AppState>, rule: AppRule) -> Result<(), String> {
    state.require_unlocked()?;
    state
        .store
        .lock()
        .unwrap()
        .upsert_rule(&rule, "[]")
        .map_err(err)
}

#[tauri::command]
pub fn delete_rule(state: State<AppState>, id: String) -> Result<(), String> {
    state.require_unlocked()?;
    state
        .store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .delete_rule(&id)
        .map_err(err)
}

#[tauri::command]
pub fn list_urls(
    state: State<AppState>,
    keyword: String,
    limit: u32,
) -> Result<Vec<UrlRecord>, String> {
    state.require_unlocked()?;
    state
        .store
        .lock()
        .unwrap()
        .list_urls(&keyword, limit)
        .map_err(err)
}

#[tauri::command]
pub fn list_shots(state: State<AppState>, limit: u32) -> Result<Vec<ShotRecord>, String> {
    state.require_unlocked()?;
    state
        .store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .list_shots(limit)
        .map_err(err)
}

#[tauri::command]
pub fn list_events(state: State<AppState>, limit: u32) -> Result<Vec<EnforceEvent>, String> {
    state.require_unlocked()?;
    state
        .store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .list_events(limit)
        .map_err(err)
}

#[tauri::command]
pub fn list_usage(state: State<AppState>, limit: u32) -> Result<Vec<UsageRecord>, String> {
    state.require_unlocked()?;
    state
        .store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .list_usage(limit)
        .map_err(err)
}

#[tauri::command]
pub fn get_usage_minutes(state: State<AppState>) -> Result<u32, String> {
    state.require_unlocked()?;
    Ok(state
        .scheduler
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .used_minutes())
}

#[tauri::command]
pub fn export_urls(state: State<AppState>, path: String) -> Result<usize, String> {
    state.require_unlocked()?;
    let urls = state
        .store
        .lock()
        .unwrap()
        .list_urls("", 100000)
        .map_err(err)?;
    let mut text = String::from("time\turl\ttitle\tbrowser\tblocked\n");
    for u in &urls {
        text.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\n",
            u.ts, u.url, u.title, u.browser, u.blocked
        ));
    }
    std::fs::write(&path, text).map_err(err)?;
    Ok(urls.len())
}

#[tauri::command]
pub fn clear_urls(state: State<AppState>) -> Result<usize, String> {
    state.require_unlocked()?;
    state
        .store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clear_urls()
        .map_err(err)
}

#[tauri::command]
pub fn clear_shots(state: State<AppState>) -> Result<usize, String> {
    state.require_unlocked()?;
    let paths = state
        .store
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clear_shots()
        .map_err(err)?;
    for p in &paths {
        let _ = std::fs::remove_file(p);
    }
    Ok(paths.len())
}

#[tauri::command]
pub fn save_shot(state: State<AppState>, path: String, dest: String) -> Result<(), String> {
    state.require_unlocked()?;
    std::fs::copy(&path, &dest).map_err(err)?;
    Ok(())
}

#[tauri::command]
pub fn selftest(state: State<AppState>) -> Result<serde_json::Value, String> {
    state.require_unlocked()?;
    Ok(crate::selftest_json())
}

/// 当前活动窗口的应用名（供「添加当前活动应用」）。
#[tauri::command]
pub fn get_active_app(state: State<AppState>) -> Result<Option<String>, String> {
    state.require_unlocked()?;
    Ok(platform::active_window().map(|(app, _)| app))
}

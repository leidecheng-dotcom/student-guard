//! 配置与规则类型。serde 可序列化，后续由 ts-rs 导出前端契约。
use serde::{Deserialize, Serialize};

/// 规则模式：允许（白名单）或禁止（黑名单）。
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RuleMode {
    Allow,
    Deny,
}

/// 一条应用规则。
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppRule {
    pub id: String,
    /// 匹配键：进程名或完整路径，不区分大小写。
    pub match_key: String,
    pub mode: RuleMode,
    pub enabled: bool,
}

/// 一个允许时段（"HH:MM"，24 小时制）。
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimeWindow {
    pub start: String,
    pub end: String,
}

/// 守护配置。
#[derive(Clone, Debug, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)] // 各管控子功能独立开关，语义上均为布尔 flag
pub struct Config {
    pub whitelist: Vec<String>,
    pub enforce_whitelist: bool,
    pub whitelist_grace_sec: u64,
    pub denylist: Vec<String>,
    pub enforce_denylist: bool,
    /// 按星期索引 0..6（0=周日）的允许时段。
    pub schedule: Vec<Vec<TimeWindow>>,
    pub enforce_schedule: bool,
    pub daily_limit_minutes: u32,
    pub enforce_daily_limit: bool,
    pub break_every_minutes: u32,
    pub break_duration_minutes: u32,
    pub enforce_break: bool,
    pub screenshot_enabled: bool,
    pub screenshot_interval_sec: u64,
    pub screenshot_keep_days: u32,
    pub url_log_enabled: bool,
    pub url_log_interval_sec: u64,
    pub url_keep_days: u32,
    pub password_hash: String,
    pub autostart: bool,
    pub hide_tray: bool,
    /// 运行模式："student"（受控）| "parent"（配置）。旧配置缺省 student。
    #[serde(default = "default_mode")]
    pub mode: String,
    /// 开机启动默认模式："student" | "parent"。
    #[serde(default = "default_mode")]
    pub boot_mode: String,
    /// 网址白名单（域名/URL 片段）。
    #[serde(default)]
    pub url_whitelist: Vec<String>,
    /// 网址黑名单。
    #[serde(default)]
    pub url_blacklist: Vec<String>,
    /// 关键词过滤（命中 url/标题即违禁）。
    #[serde(default)]
    pub url_keywords: Vec<String>,
    /// 启用网址过滤。
    #[serde(default)]
    pub enforce_url_filter: bool,
    /// 只允许访问网址白名单（勾选后非白名单一律违禁）。
    #[serde(default)]
    pub url_whitelist_only: bool,
    /// 7×48 时段网格（7 天 × 48 半小时，true=允许）。空则回退 schedule 时间窗。
    #[serde(default)]
    pub time_grid: Vec<Vec<bool>>,
    /// 禁止时段自动断网（opt-in，Windows）。
    #[serde(default)]
    pub disconnect_network: bool,
    /// 隐藏通知提示。
    #[serde(default)]
    pub hide_notifications: bool,
    /// 超时锁屏前的缓冲倒计时秒数（屏幕中央大字提醒，期间可继续操作）。
    #[serde(default = "default_lock_warn_sec")]
    pub lock_warn_sec: u64,
    /// 单次使用（临时场景）结束时间戳（epoch 秒）；0=未设置。到点即锁定，重启不绕过。
    #[serde(default)]
    pub session_end_ts: i64,
    /// 手动暂停（顶部停止按钮）：全屏遮挡 + 停止计时 + 静音；点继续恢复。持久化防重启绕过。
    #[serde(default)]
    pub paused: bool,
}

fn default_mode() -> String {
    "student".to_string()
}

fn default_lock_warn_sec() -> u64 {
    20
}

impl Default for Config {
    fn default() -> Self {
        let day = vec![TimeWindow {
            start: "08:00".into(),
            end: "21:00".into(),
        }];
        Self {
            whitelist: vec![
                "chrome.exe".into(),
                "msedge.exe".into(),
                "explorer.exe".into(),
            ],
            enforce_whitelist: false,
            whitelist_grace_sec: 5,
            denylist: vec![],
            enforce_denylist: false,
            schedule: vec![day; 7],
            enforce_schedule: false,
            daily_limit_minutes: 120,
            enforce_daily_limit: false,
            break_every_minutes: 45,
            break_duration_minutes: 5,
            enforce_break: false,
            screenshot_enabled: false,
            screenshot_interval_sec: 60,
            screenshot_keep_days: 7,
            url_log_enabled: false,
            url_log_interval_sec: 30,
            url_keep_days: 7,
            password_hash: String::new(),
            autostart: true,
            hide_tray: false,
            mode: default_mode(),
            boot_mode: default_mode(),
            url_whitelist: vec![],
            url_blacklist: vec![],
            url_keywords: vec![],
            enforce_url_filter: false,
            url_whitelist_only: false,
            time_grid: vec![],
            disconnect_network: false,
            hide_notifications: false,
            lock_warn_sec: 20,
            session_end_ts: 0,
            paused: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_serde_roundtrip() {
        let cfg = Config::default();
        let json = serde_json::to_string(&cfg).unwrap();
        let back: Config = serde_json::from_str(&json).unwrap();
        assert_eq!(back.whitelist_grace_sec, cfg.whitelist_grace_sec);
        assert_eq!(back.schedule.len(), 7);
        assert_eq!(back.daily_limit_minutes, 120);
    }

    #[test]
    fn rule_mode_lowercase() {
        let r = AppRule {
            id: "1".into(),
            match_key: "game.exe".into(),
            mode: RuleMode::Deny,
            enabled: true,
        };
        let json = serde_json::to_string(&r).unwrap();
        assert!(json.contains("\"deny\""));
    }
}

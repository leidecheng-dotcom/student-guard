//! 使用时长调度：每日累计、上限、视力休息、独立开关。注入时钟便于单测。
//! 内部以整数秒计量，避免浮点转换误差。
use crate::schedule::allowed_now;
use crate::types::Config;
use chrono::{DateTime, Datelike, Local};

/// 强制动作。
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize)]
pub enum Action {
    Allow,
    Lock,
    Shutdown,
}

/// 调度决策。
#[derive(Clone, Debug, serde::Serialize)]
pub struct Decision {
    pub action: Action,
    pub reason: String,
    pub used_minutes: u32,
    pub limit_minutes: u32,
    pub in_break: bool,
    pub break_remaining_sec: u32,
}

/// 使用时长调度器（有状态：累计/休息倒计时/跨日重置）。
#[derive(Default)]
pub struct Scheduler {
    used_sec_today: u64,
    used_sec_since_break: u64,
    break_remaining_sec: u64,
    key: Option<String>,
    last_tick: Option<DateTime<Local>>,
}

fn day_key(now: &DateTime<Local>) -> String {
    format!("{}-{}-{}", now.year(), now.month(), now.day())
}

fn to_u32(v: u64) -> u32 {
    u32::try_from(v).unwrap_or(u32::MAX)
}

/// 剩余分钟：启用每日上限且 >0 时 = max(0, limit−used)；否则 None（不限）。
pub fn remaining_minutes(cfg: &Config, used_minutes: u32) -> Option<u32> {
    if cfg.enforce_daily_limit && cfg.daily_limit_minutes > 0 {
        Some(cfg.daily_limit_minutes.saturating_sub(used_minutes))
    } else {
        None
    }
}

/// 单次使用剩余秒：`session_end_ts>0` 时 = max(0, end−now)；否则 None（未设置）。
pub fn session_remaining_sec(cfg: &Config, now: &DateTime<Local>) -> Option<i64> {
    if cfg.session_end_ts > 0 {
        Some((cfg.session_end_ts - now.timestamp()).max(0))
    } else {
        None
    }
}

impl Scheduler {
    pub fn new() -> Self {
        Self::default()
    }

    /// 推进一个 tick。单次 delta 上限 5s，防休眠后暴增。
    /// 计时条件：学生模式 + 未锁屏 + 未暂停（不再剔除 AFK，看电影等无输入也算使用）。
    /// 已达每日上限锁屏后停止累计；暂停/家长模式由引擎提前返回不计时。
    pub fn tick(&mut self, cfg: &Config, now: DateTime<Local>) -> Decision {
        let k = day_key(&now);
        if self.key.as_deref() != Some(k.as_str()) {
            self.key = Some(k);
            self.used_sec_today = 0;
            self.used_sec_since_break = 0;
            self.break_remaining_sec = 0;
        }
        let delta = self.last_tick.map_or(0, |prev| {
            u64::try_from((now - prev).num_seconds().clamp(0, 5)).unwrap_or(0)
        });
        self.last_tick = Some(now);

        // 手动暂停：停止计时（引擎另显示全屏遮挡罩）。
        if cfg.paused {
            return self.decision(Action::Lock, "已暂停", cfg, false);
        }
        let any = cfg.enforce_schedule || cfg.enforce_daily_limit || cfg.enforce_break;
        let in_sched = allowed_now(cfg, &now);

        if self.break_remaining_sec > 0 {
            self.break_remaining_sec = self.break_remaining_sec.saturating_sub(delta);
            return self.decision(Action::Lock, "视力保护：强制休息中", cfg, true);
        }
        // 单次使用（临时场景）：独立覆盖每日/时段管控。会话内放行，到点锁定。
        if cfg.session_end_ts > 0 {
            if now.timestamp() >= cfg.session_end_ts {
                return self.decision(Action::Lock, "单次使用时间已到", cfg, false);
            }
            return self.decision(Action::Allow, "单次使用中", cfg, false);
        }
        if !any {
            return self.decision(Action::Allow, "未启用时间管控", cfg, false);
        }
        if cfg.enforce_schedule && !in_sched {
            return self.decision(Action::Lock, "当前不在允许时段", cfg, false);
        }
        let over_limit = cfg.enforce_daily_limit
            && cfg.daily_limit_minutes > 0
            && self.used_sec_today >= u64::from(cfg.daily_limit_minutes) * 60;
        // 已达上限：锁屏且停止累计（锁屏期间学生无法使用，不计时长）。
        if over_limit {
            return self.decision(Action::Lock, "今日使用时间已达上限", cfg, false);
        }
        // 未启用时段管控时全天累计；启用时仅允许时段累计（不剔除 AFK）。
        if !cfg.enforce_schedule || in_sched {
            self.used_sec_today += delta;
            self.used_sec_since_break += delta;
        }
        if cfg.enforce_daily_limit
            && cfg.daily_limit_minutes > 0
            && self.used_sec_today >= u64::from(cfg.daily_limit_minutes) * 60
        {
            // 超期只锁屏，不关机（密码不对外，锁屏即可阻断）。
            return self.decision(Action::Lock, "今日使用时间已达上限", cfg, false);
        }
        if cfg.enforce_break
            && cfg.break_every_minutes > 0
            && self.used_sec_since_break >= u64::from(cfg.break_every_minutes) * 60
        {
            self.break_remaining_sec = u64::from(cfg.break_duration_minutes.max(1)) * 60;
            self.used_sec_since_break = 0;
            return self.decision(Action::Lock, "视力保护：强制休息中", cfg, true);
        }
        self.decision(Action::Allow, "允许使用", cfg, false)
    }

    fn decision(&self, action: Action, reason: &str, cfg: &Config, in_break: bool) -> Decision {
        Decision {
            action,
            reason: reason.into(),
            used_minutes: to_u32(self.used_sec_today / 60),
            limit_minutes: cfg.daily_limit_minutes,
            in_break,
            break_remaining_sec: to_u32(self.break_remaining_sec),
        }
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn used_minutes(&self) -> u32 {
        to_u32(self.used_sec_today / 60)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn base() -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 1, 5, 10, 0, 0).unwrap()
    }

    fn run(cfg: &Config, start: DateTime<Local>, steps: u32) -> Decision {
        let mut s = Scheduler::new();
        let mut last = s.tick(cfg, start);
        for i in 1..steps {
            let t = start + chrono::Duration::seconds(i64::from(i) * 5);
            last = s.tick(cfg, t);
        }
        last
    }

    #[test]
    fn disabled_allows() {
        assert_eq!(run(&Config::default(), base(), 3).action, Action::Allow);
    }

    #[test]
    fn daily_limit_locks() {
        let cfg = Config {
            enforce_daily_limit: true,
            daily_limit_minutes: 1,
            ..Default::default()
        };
        assert_eq!(run(&cfg, base(), 13).action, Action::Lock);
    }

    #[test]
    fn daily_limit_locks_not_shutdown() {
        let cfg = Config {
            enforce_daily_limit: true,
            daily_limit_minutes: 1,
            ..Default::default()
        };
        // 超期只锁屏，不关机。
        assert_eq!(run(&cfg, base(), 13).action, Action::Lock);
    }

    #[test]
    fn lock_stops_counting() {
        let cfg = Config {
            enforce_daily_limit: true,
            daily_limit_minutes: 1,
            ..Default::default()
        };
        let mut s = Scheduler::new();
        let start = base();
        for i in 0..13 {
            s.tick(&cfg, start + chrono::Duration::seconds(i64::from(i) * 5));
        }
        assert_eq!(s.used_minutes(), 1);
        // 锁屏后继续 tick，使用时长不再增长（锁屏期间不计时长）。
        for i in 13..30 {
            s.tick(&cfg, start + chrono::Duration::seconds(i64::from(i) * 5));
        }
        assert_eq!(s.used_minutes(), 1);
    }

    #[test]
    fn paused_stops_counting() {
        let cfg = Config {
            enforce_daily_limit: true,
            daily_limit_minutes: 120,
            ..Default::default()
        };
        let mut s = Scheduler::new();
        let start = base();
        for i in 0..13 {
            s.tick(&cfg, start + chrono::Duration::seconds(i64::from(i) * 5));
        }
        assert_eq!(s.used_minutes(), 1);
        // 暂停后继续 tick，使用时长不再增长。
        let paused = Config {
            paused: true,
            ..cfg.clone()
        };
        for i in 13..30 {
            let d = s.tick(&paused, start + chrono::Duration::seconds(i64::from(i) * 5));
            assert_eq!(d.reason, "已暂停");
        }
        assert_eq!(s.used_minutes(), 1);
        // 恢复后继续累计。
        for i in 30..43 {
            s.tick(&cfg, start + chrono::Duration::seconds(i64::from(i) * 5));
        }
        assert_eq!(s.used_minutes(), 2);
    }

    #[test]
    fn afk_now_counted() {
        // 去除 AFK：无键鼠输入也累计（看电影算使用），tick 不再区分活跃。
        let cfg = Config {
            enforce_daily_limit: true,
            daily_limit_minutes: 120,
            ..Default::default()
        };
        let mut s = Scheduler::new();
        let start = base();
        for i in 0..13 {
            s.tick(&cfg, start + chrono::Duration::seconds(i64::from(i) * 5));
        }
        assert_eq!(s.used_minutes(), 1);
    }

    #[test]
    fn outside_schedule_locks() {
        let cfg = Config {
            enforce_schedule: true,
            ..Default::default()
        };
        let night = Local.with_ymd_and_hms(2026, 1, 5, 23, 0, 0).unwrap();
        assert_eq!(Scheduler::new().tick(&cfg, night).action, Action::Lock);
    }

    #[test]
    fn break_triggers_then_unlocks() {
        let cfg = Config {
            enforce_break: true,
            break_every_minutes: 1,
            break_duration_minutes: 1,
            ..Default::default()
        };
        let mut s = Scheduler::new();
        let start = base();
        let mut triggered = false;
        for i in 0..13 {
            if s.tick(&cfg, start + chrono::Duration::seconds(i64::from(i) * 5))
                .in_break
            {
                triggered = true;
                break;
            }
        }
        assert!(triggered, "应触发休息");
        let mut unlocked = false;
        for i in 13..30 {
            if s.tick(&cfg, start + chrono::Duration::seconds(i64::from(i) * 5))
                .action
                == Action::Allow
            {
                unlocked = true;
                break;
            }
        }
        assert!(unlocked, "休息结束应解锁");
    }

    #[test]
    fn cross_day_resets() {
        let cfg = Config {
            enforce_daily_limit: true,
            daily_limit_minutes: 1,
            ..Default::default()
        };
        let mut s = Scheduler::new();
        let start = base();
        for i in 0..13 {
            s.tick(&cfg, start + chrono::Duration::seconds(i64::from(i) * 5));
        }
        assert!(s.used_minutes() >= 1);
        let next_day = Local.with_ymd_and_hms(2026, 1, 6, 10, 0, 0).unwrap();
        s.tick(&cfg, next_day);
        assert_eq!(s.used_minutes(), 0);
    }

    #[test]
    fn session_expiry_locks() {
        let start = base();
        let cfg = Config {
            session_end_ts: start.timestamp() + 60,
            ..Default::default()
        };
        let mut s = Scheduler::new();
        // 会话内放行
        assert_eq!(s.tick(&cfg, start).action, Action::Allow);
        // 到点锁定
        let end = start + chrono::Duration::seconds(61);
        assert_eq!(s.tick(&cfg, end).action, Action::Lock);
        // 取消单次（end=0）恢复放行
        let off = Config {
            session_end_ts: 0,
            ..cfg
        };
        assert_eq!(s.tick(&off, end).action, Action::Allow);
    }

    #[test]
    fn session_overrides_schedule() {
        let night = Local.with_ymd_and_hms(2026, 1, 5, 23, 0, 0).unwrap();
        let cfg = Config {
            enforce_schedule: true,
            session_end_ts: night.timestamp() + 600,
            ..Default::default()
        };
        // 无单次：夜间禁止时段锁定
        let no_session = Config {
            session_end_ts: 0,
            ..cfg.clone()
        };
        assert_eq!(
            Scheduler::new().tick(&no_session, night).action,
            Action::Lock
        );
        // 有单次（未到期）：放行，覆盖时段管控（临时场景）
        assert_eq!(Scheduler::new().tick(&cfg, night).action, Action::Allow);
    }

    #[test]
    fn session_remaining_calc() {
        let now = base();
        let cfg = Config {
            session_end_ts: now.timestamp() + 120,
            ..Default::default()
        };
        assert_eq!(session_remaining_sec(&cfg, &now), Some(120));
        let past = now + chrono::Duration::seconds(200);
        assert_eq!(session_remaining_sec(&cfg, &past), Some(0));
        assert_eq!(session_remaining_sec(&Config::default(), &now), None);
    }

    #[test]
    fn remaining_minutes_calc() {
        let cfg = Config {
            enforce_daily_limit: true,
            daily_limit_minutes: 120,
            ..Default::default()
        };
        assert_eq!(remaining_minutes(&cfg, 30), Some(90));
        assert_eq!(remaining_minutes(&cfg, 200), Some(0));
        let off = Config {
            enforce_daily_limit: false,
            ..cfg
        };
        assert_eq!(remaining_minutes(&off, 30), None);
    }
}

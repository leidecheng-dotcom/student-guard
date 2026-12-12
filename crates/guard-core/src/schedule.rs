//! 时段判定：解析 "HH:MM"、时间窗与按星期的允许时段（含跨午夜）。
use crate::types::{Config, TimeWindow};
use chrono::{DateTime, Datelike, Local, Timelike};

/// 解析 "HH:MM" 为当日分钟数；非法返回 None。
pub fn parse_hm(s: &str) -> Option<u32> {
    let (h, m) = s.trim().split_once(':')?;
    let h: u32 = h.parse().ok()?;
    let m: u32 = m.parse().ok()?;
    if h > 23 || m > 59 {
        return None;
    }
    Some(h * 60 + m)
}

/// 当前时刻是否落在任一时间窗内（支持跨午夜）。
pub fn within_windows(windows: &[TimeWindow], now: &DateTime<Local>) -> bool {
    let cur = now.hour() * 60 + now.minute();
    windows
        .iter()
        .any(|w| match (parse_hm(&w.start), parse_hm(&w.end)) {
            (Some(a), Some(b)) => {
                if a <= b {
                    cur >= a && cur < b
                } else {
                    cur >= a || cur < b
                }
            }
            _ => false,
        })
}

/// 按星期（0=周日）取允许时段并判定。
pub fn within_schedule(schedule: &[Vec<TimeWindow>], now: &DateTime<Local>) -> bool {
    let day = now.weekday().num_days_from_sunday() as usize;
    schedule.get(day).is_some_and(|w| within_windows(w, now))
}

/// 7×48 半小时网格判定（true=允许）。
pub fn within_grid(grid: &[Vec<bool>], now: &DateTime<Local>) -> bool {
    let day = now.weekday().num_days_from_sunday() as usize;
    let slot = ((now.hour() * 60 + now.minute()) / 30) as usize;
    grid.get(day)
        .and_then(|row| row.get(slot))
        .copied()
        .unwrap_or(false)
}

/// 当前是否允许：优先 7×48 网格，空则回退时间窗。
pub fn allowed_now(cfg: &Config, now: &DateTime<Local>) -> bool {
    if cfg.time_grid.is_empty() {
        within_schedule(&cfg.schedule, now)
    } else {
        within_grid(&cfg.time_grid, now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(h: u32, m: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 1, 5, h, m, 0).unwrap()
    }

    #[test]
    fn parse_valid() {
        assert_eq!(parse_hm("08:30"), Some(510));
        assert_eq!(parse_hm("00:00"), Some(0));
        assert_eq!(parse_hm("23:59"), Some(1439));
    }

    #[test]
    fn parse_invalid() {
        assert_eq!(parse_hm("24:00"), None);
        assert_eq!(parse_hm("12:60"), None);
        assert_eq!(parse_hm("abc"), None);
        assert_eq!(parse_hm("8"), None);
    }

    #[test]
    fn normal_window() {
        let w = vec![TimeWindow {
            start: "08:00".into(),
            end: "21:00".into(),
        }];
        assert!(within_windows(&w, &at(10, 0)));
        assert!(!within_windows(&w, &at(21, 0)));
        assert!(!within_windows(&w, &at(7, 59)));
    }

    #[test]
    fn cross_midnight() {
        let w = vec![TimeWindow {
            start: "22:00".into(),
            end: "06:00".into(),
        }];
        assert!(within_windows(&w, &at(23, 30)));
        assert!(within_windows(&w, &at(2, 0)));
        assert!(!within_windows(&w, &at(12, 0)));
    }

    #[test]
    fn empty_schedule_denies() {
        assert!(!within_schedule(&[], &at(10, 0)));
    }

    #[test]
    fn grid_half_hour_slots() {
        let mut grid = vec![vec![false; 48]; 7];
        // 周一(index1) 10:00-10:30 允许 → slot 20
        grid[1][20] = true;
        let mon10 = Local.with_ymd_and_hms(2026, 1, 5, 10, 0, 0).unwrap(); // 2026-01-05 周一
        let mon1030 = Local.with_ymd_and_hms(2026, 1, 5, 10, 30, 0).unwrap();
        assert!(within_grid(&grid, &mon10));
        assert!(!within_grid(&grid, &mon1030));
        let cfg = Config {
            time_grid: grid,
            ..Default::default()
        };
        assert!(allowed_now(&cfg, &mon10));
        assert!(!allowed_now(&cfg, &mon1030));
        // 空网格回退时间窗
        let cfg2 = Config::default();
        assert!(allowed_now(&cfg2, &mon10));
    }
}

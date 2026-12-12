//! `ActivityWatch` 式心跳合并 + AFK 剔除（纯逻辑）。
use chrono::{DateTime, Local};

/// 一次活动窗口心跳。
#[derive(Clone, Debug)]
pub struct Heartbeat {
    pub ts: DateTime<Local>,
    pub app: String,
    pub title: String,
    pub afk: bool,
}

/// 合并后的使用段。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UsageSegment {
    pub app: String,
    pub title: String,
    pub start: DateTime<Local>,
    pub end: DateTime<Local>,
    pub duration_sec: u64,
}

/// 合并相邻同 app/title 的非 AFK 心跳（间隔不超过 `pulse_sec`）。
pub fn merge_heartbeats(hbs: &[Heartbeat], pulse_sec: u64) -> Vec<UsageSegment> {
    let mut sorted: Vec<&Heartbeat> = hbs.iter().filter(|h| !h.afk).collect();
    sorted.sort_by_key(|h| h.ts);
    let mut out: Vec<UsageSegment> = Vec::new();
    for h in sorted {
        if let Some(last) = out.last_mut() {
            let gap = (h.ts - last.end).num_seconds();
            if last.app == h.app
                && last.title == h.title
                && gap >= 0
                && gap.unsigned_abs() <= pulse_sec
            {
                last.end = h.ts;
                last.duration_sec =
                    u64::try_from((last.end - last.start).num_seconds().max(0)).unwrap_or(0);
                continue;
            }
        }
        out.push(UsageSegment {
            app: h.app.clone(),
            title: h.title.clone(),
            start: h.ts,
            end: h.ts,
            duration_sec: 0,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn hb(sec: i64, app: &str, afk: bool) -> Heartbeat {
        let base = Local.with_ymd_and_hms(2026, 1, 5, 10, 0, 0).unwrap();
        Heartbeat {
            ts: base + chrono::Duration::seconds(sec),
            app: app.into(),
            title: "t".into(),
            afk,
        }
    }

    #[test]
    fn merges_adjacent_same_app() {
        let hbs = vec![
            hb(0, "chrome", false),
            hb(3, "chrome", false),
            hb(6, "chrome", false),
        ];
        let segs = merge_heartbeats(&hbs, 5);
        assert_eq!(segs.len(), 1);
        assert_eq!(segs[0].duration_sec, 6);
    }

    #[test]
    fn afk_excluded() {
        let hbs = vec![
            hb(0, "chrome", false),
            hb(3, "chrome", true),
            hb(6, "chrome", false),
        ];
        let segs = merge_heartbeats(&hbs, 5);
        // AFK 心跳被剔除，0 与 6 间隔 6 > pulse 5 → 两段
        assert_eq!(segs.len(), 2);
    }

    #[test]
    fn different_app_splits() {
        let hbs = vec![hb(0, "chrome", false), hb(3, "game", false)];
        let segs = merge_heartbeats(&hbs, 5);
        assert_eq!(segs.len(), 2);
    }

    #[test]
    fn gap_too_large_splits() {
        let hbs = vec![hb(0, "chrome", false), hb(30, "chrome", false)];
        let segs = merge_heartbeats(&hbs, 5);
        assert_eq!(segs.len(), 2);
    }
}

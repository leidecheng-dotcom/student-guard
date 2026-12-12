//! guard-core：学生模式管控的纯逻辑核心（与平台无关，可单测）。
//! 包含配置/规则类型、时段判定、使用时长调度、白黑名单匹配、心跳合并与平台 trait。
#![allow(clippy::module_name_repetitions)]
#![allow(clippy::must_use_candidate)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]

pub mod heartbeat;
pub mod platform;
pub mod rules;
pub mod schedule;
pub mod scheduler;
pub mod types;

pub use heartbeat::{Heartbeat, UsageSegment, merge_heartbeats};
pub use platform::{ProcessInfo, ProcessKiller, ProcessLister, ScreenCapturer, SystemActions};
pub use rules::{Verdict, evaluate, is_protected, matches_key, student_blocked, url_blocked};
pub use schedule::{allowed_now, parse_hm, within_grid, within_schedule, within_windows};
pub use scheduler::{Action, Decision, Scheduler, remaining_minutes, session_remaining_sec};
pub use types::{AppRule, Config, RuleMode, TimeWindow};

//! 平台抽象 trait：Windows 真实实现 / macOS 模拟实现均实现这些接口。
/// 进程信息。
#[derive(Clone, Debug)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub path: Option<String>,
    /// 会话 ID（用于仅管控同会话进程）。
    pub session_id: Option<u32>,
}

/// 枚举运行进程。
pub trait ProcessLister {
    fn list(&self) -> Vec<ProcessInfo>;
}

/// 终止进程。
pub trait ProcessKiller {
    fn kill(&self, pid: u32) -> bool;
}

/// 抓取全屏 JPEG。
pub trait ScreenCapturer {
    fn capture_jpeg(&self) -> Option<Vec<u8>>;
}

/// 系统强制动作（关机/锁屏）。
pub trait SystemActions {
    fn shutdown(&self, seconds: u32) -> bool;
    fn lock_workstation(&self) -> bool;
}

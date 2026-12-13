//! 应用共享状态。
use chrono::{DateTime, Local};
use guard_core::scheduler::Scheduler;
use guard_core::types::Config;
use guard_store::Store;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Instant;

/// 守护共享状态（tauri manage）。
pub struct AppState {
    pub store: Mutex<Store>,
    pub scheduler: Mutex<Scheduler>,
    pub config: Mutex<Config>,
    /// 非白名单进程首次发现时刻（宽限期计时）。
    pub grace: Mutex<HashMap<u32, Instant>>,
    pub shots_dir: PathBuf,
    pub last_shot: Mutex<Option<Instant>>,
    pub last_url: Mutex<Option<Instant>>,
    /// 无头测试模式：只记录不执行强制动作。
    pub headless: bool,
    /// 监护人密码已解锁会话（配置/敏感读取门禁）。
    unlocked: Mutex<bool>,
    /// 断网当前状态（避免每 tick 重复切换网卡）。
    pub net_disabled: Mutex<bool>,
    /// 超限关机已触发（避免每 tick 重复发关机命令）。
    pub shutdown_sent: Mutex<bool>,
    /// hosts 黑名单签名（变化时才重写 hosts）。
    pub hosts_sig: Mutex<String>,
    /// 超时锁屏缓冲倒计时起点（None=未在缓冲；Some=大字倒计时进行中）。
    pub lock_warn_start: Mutex<Option<Instant>>,
    /// 暂停/锁屏时由本程序静音（解除时据此取消静音，避免误改用户原音量状态）。
    pub muted_by_us: Mutex<bool>,
    /// 正式锁屏是否生效（缓冲倒计时期间为 false；锁屏或暂停任一即静音）。
    pub lock_active: Mutex<bool>,
    /// 计时冻结锚点：进入暂停/家长模式的时刻。恢复时把冻结时长补回单次截止时间，
    /// 使单次倒计时在暂停/家长期间不走（None=正在计时）。
    pub frozen_since: Mutex<Option<DateTime<Local>>>,
}

impl AppState {
    pub fn new(store: Store, shots_dir: PathBuf, headless: bool) -> Self {
        let config = store.load_config().unwrap_or_default();
        Self {
            store: Mutex::new(store),
            scheduler: Mutex::new(Scheduler::new()),
            config: Mutex::new(config),
            grace: Mutex::new(HashMap::new()),
            shots_dir,
            last_shot: Mutex::new(None),
            last_url: Mutex::new(None),
            headless,
            unlocked: Mutex::new(false),
            net_disabled: Mutex::new(false),
            shutdown_sent: Mutex::new(false),
            hosts_sig: Mutex::new(String::new()),
            lock_warn_start: Mutex::new(None),
            muted_by_us: Mutex::new(false),
            lock_active: Mutex::new(false),
            frozen_since: Mutex::new(None),
        }
    }

    pub fn snapshot_config(&self) -> Config {
        self.config
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    pub fn require_unlocked(&self) -> Result<(), String> {
        if *self.unlocked.lock().unwrap_or_else(|e| e.into_inner()) {
            Ok(())
        } else {
            Err("需要监护人密码".to_string())
        }
    }

    pub fn set_unlocked(&self, v: bool) {
        *self.unlocked.lock().unwrap_or_else(|e| e.into_inner()) = v;
    }

    /// 收敛系统静音：正式锁屏或手动暂停任一生效即静音，两者均解除才恢复声音。
    /// 仅切换由本程序引起的静音（`muted_by_us`），避免误改用户原音量状态；
    /// 锁屏与暂停共用此标记，避免重复切换导致音量状态错乱。无头测试模式不动音量。
    pub fn reconcile_mute(&self) {
        if self.headless {
            return;
        }
        let want = self.snapshot_config().paused
            || *self.lock_active.lock().unwrap_or_else(|e| e.into_inner());
        let mut muted = self.muted_by_us.lock().unwrap_or_else(|e| e.into_inner());
        if want && !*muted {
            crate::platform::set_mute(true);
            *muted = true;
        } else if !want && *muted {
            crate::platform::set_mute(false);
            *muted = false;
        }
    }
}

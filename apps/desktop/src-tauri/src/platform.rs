//! 平台执行层：进程/截屏/系统动作/活动窗口/AFK/浏览器网址。
//! Windows 真实执行；macOS 用于开发预览（部分动作模拟）。
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::module_name_repetitions)]

use guard_core::platform::{
    ProcessInfo, ProcessKiller, ProcessLister, ScreenCapturer, SystemActions,
};
use std::path::PathBuf;

/// 进程枚举（sysinfo，跨平台）。
pub struct SysProcessLister;

impl ProcessLister for SysProcessLister {
    fn list(&self) -> Vec<ProcessInfo> {
        let Ok(mut sys) = sysinfo::System::new() else {
            return Vec::new();
        };
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        sys.processes()
            .values()
            .map(|p| ProcessInfo {
                pid: p.pid().as_u32(),
                name: p.name().to_string_lossy().into_owned(),
                path: p.exe().map(|e| e.to_string_lossy().into_owned()),
                session_id: p.session_id().map(|s| s.as_u32()),
            })
            .collect()
    }
}

/// 守护自身所在会话 ID。
pub fn own_session_id() -> Option<u32> {
    let Ok(mut sys) = sysinfo::System::new() else {
        return None;
    };
    let pid = sysinfo::Pid::from_u32(std::process::id());
    sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
    sys.process(pid)
        .and_then(|p| p.session_id())
        .map(|s| s.as_u32())
}

/// 进程终止（sysinfo）。
pub struct SysKiller;

impl ProcessKiller for SysKiller {
    fn kill(&self, pid: u32) -> bool {
        let Ok(mut sys) = sysinfo::System::new() else {
            return false;
        };
        let pids = [sysinfo::Pid::from_u32(pid)];
        sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&pids), true);
        sys.process(sysinfo::Pid::from_u32(pid))
            .is_some_and(|p| p.kill())
    }
}

/// 全屏截屏（xcap → JPEG）。
pub struct XcapCapturer;

impl ScreenCapturer for XcapCapturer {
    fn capture_jpeg(&self) -> Option<Vec<u8>> {
        let monitors = xcap::Monitor::all().ok()?;
        let mon = monitors.into_iter().next()?;
        let img = mon.capture_image().ok()?;
        let mut buf = Vec::new();
        let dynimg = image::DynamicImage::ImageRgba8(img);
        dynimg
            .write_to(
                &mut std::io::Cursor::new(&mut buf),
                image::ImageFormat::Jpeg,
            )
            .ok()?;
        Some(buf)
    }
}

/// 截屏尺寸（取主显示器）。
pub fn primary_screen_size() -> (u32, u32) {
    xcap::Monitor::all()
        .ok()
        .and_then(|m| m.into_iter().next())
        .map(|m| (m.width().unwrap_or(0), m.height().unwrap_or(0)))
        .unwrap_or((0, 0))
}

/// 系统强制动作。
pub struct OsActions;

impl SystemActions for OsActions {
    fn shutdown(&self, seconds: u32) -> bool {
        #[cfg(windows)]
        {
            std::process::Command::new("shutdown")
                .args([
                    "/s",
                    "/t",
                    &seconds.to_string(),
                    "/c",
                    "StudentGuard：使用时间已到",
                ])
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
        #[cfg(not(windows))]
        {
            let _ = seconds;
            false
        }
    }

    fn lock_workstation(&self) -> bool {
        #[cfg(windows)]
        {
            std::process::Command::new("rundll32.exe")
                .arg("user32.dll,LockWorkStation")
                .status()
                .map(|s| s.success())
                .unwrap_or(false)
        }
        #[cfg(not(windows))]
        {
            false
        }
    }
}

/// 当前活动窗口 (app, title)。
pub fn active_window() -> Option<(String, String)> {
    let w = active_win_pos_rs::get_active_window().ok()?;
    Some((w.app_name, w.title))
}

/// 距上次键鼠输入的秒数（AFK 判定）。跨平台 `user-idle`，无需 unsafe。
pub fn afk_seconds() -> u64 {
    user_idle::UserIdle::get_time()
        .map(|t| t.as_seconds())
        .unwrap_or(0)
}

/// 各浏览器 History 数据库路径（browser, path）。
pub fn browser_histories() -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    let home = dirs::home_dir().unwrap_or_default();
    #[cfg(windows)]
    {
        let la = dirs::data_local_dir().unwrap_or_else(|| home.join("AppData\\Local"));
        out.push((
            "Chrome".into(),
            la.join("Google\\Chrome\\User Data\\Default\\History"),
        ));
        out.push((
            "Edge".into(),
            la.join("Microsoft\\Edge\\User Data\\Default\\History"),
        ));
    }
    #[cfg(target_os = "macos")]
    {
        out.push((
            "Chrome".into(),
            home.join("Library/Application Support/Google/Chrome/Default/History"),
        ));
        out.push((
            "Edge".into(),
            home.join("Library/Application Support/Microsoft Edge/Default/History"),
        ));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        out.push((
            "Chrome".into(),
            home.join(".config/google-chrome/Default/History"),
        ));
    }
    out
}

/// 一条网址访问。
#[derive(Clone, Debug)]
pub struct UrlVisit {
    pub ts: i64,
    pub url: String,
    pub title: String,
    pub browser: String,
}

/// 读取浏览器 History（先复制再只读打开，避免锁）。Chrome/Edge 时间戳为 1601 起的微秒。
pub fn read_history_urls(browser: &str, path: &std::path::Path) -> Vec<UrlVisit> {
    if !path.exists() {
        return Vec::new();
    }
    let tmp = std::env::temp_dir().join(format!("sg-hist-{}-{}.db", std::process::id(), browser));
    if std::fs::copy(path, &tmp).is_err() {
        return Vec::new();
    }
    let Ok(conn) = rusqlite::Connection::open_with_flags(
        &tmp,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX,
    ) else {
        let _ = std::fs::remove_file(&tmp);
        return Vec::new();
    };
    let mut out = Vec::new();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT url, title, last_visit_time FROM urls ORDER BY last_visit_time DESC LIMIT 1000",
    ) {
        if let Ok(rows) = stmt.query_map([], |row| {
            let url: String = row.get(0)?;
            let title: String = row.get::<_, Option<String>>(1)?.unwrap_or_default();
            let chrome_ts: i64 = row.get(2)?;
            Ok((url, title, chrome_ts))
        }) {
            for r in rows.flatten() {
                let (url, title, chrome_ts) = r;
                let unix = chrome_ts / 1_000_000 - 11_644_473_600;
                out.push(UrlVisit {
                    ts: unix,
                    url,
                    title,
                    browser: browser.to_string(),
                });
            }
        }
    }
    let _ = std::fs::remove_file(&tmp);
    out
}

/// 采集所有浏览器网址。
pub fn collect_urls() -> Vec<UrlVisit> {
    let mut all = Vec::new();
    for (browser, path) in browser_histories() {
        all.extend(read_history_urls(&browser, &path));
    }
    all
}

/// 启用/禁用网络适配器（Windows，opt-in 禁止时段断网）。用 netsh（不_spawn powershell，
/// 避免与学生模式阻断 powershell 冲突）。其它平台 no-op。
pub fn set_network(enabled: bool) -> bool {
    #[cfg(windows)]
    {
        let Ok(out) = std::process::Command::new("netsh")
            .args(["interface", "show", "interface"])
            .output()
        else {
            return false;
        };
        let text = String::from_utf8_lossy(&out.stdout);
        let name = text.lines().find_map(|l| {
            let low = l.to_lowercase();
            let connected = low.contains("connected") || l.contains("已连接");
            let dedicated = low.contains("dedicated") || l.contains("专用");
            if connected && dedicated {
                l.split_whitespace().last().map(|s| s.to_string())
            } else {
                None
            }
        });
        let Some(name) = name else { return false };
        let admin = if enabled { "enable" } else { "disable" };
        std::process::Command::new("netsh")
            .args([
                "interface",
                "set",
                "interface",
                &format!("name={name}"),
                &format!("admin={admin}"),
            ])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        false
    }
}

/// 绝对设置系统静音（COM `IAudioEndpointVolume.SetMute`）。
/// 用绝对状态而非静音键翻转：无论系统当前是否静音都能正确置位，避免「已静音再翻转反而取消静音」。
pub fn set_mute(mute: bool) {
    #[cfg(windows)]
    {
        let flag = if mute { "$true" } else { "$false" };
        let script = format!(
            "Add-Type -TypeDefinition '{cs}'; [A]::Set({flag})",
            cs = MUTE_CS
        );
        let _ = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output();
    }
    #[cfg(not(windows))]
    let _ = mute;
}

/// C# COM 互操作：取默认渲染端点的 `IAudioEndpointVolume` 并 `SetMute`（仅声明到 SetMute 的 vtable）。
#[cfg(windows)]
const MUTE_CS: &str = r#"
using System;
using System.Runtime.InteropServices;
[Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
public interface IAudioEndpointVolume {
  int RegisterControlChangeNotify(IntPtr n);
  int UnregisterControlChangeNotify(IntPtr n);
  int GetChannelCount(out uint c);
  int SetMasterVolumeLevel(float l, Guid g);
  int SetMasterVolumeLevelScalar(float l, Guid g);
  int GetMasterVolumeLevel(out float l);
  int GetMasterVolumeLevelScalar(out float l);
  int SetChannelVolumeLevel(uint c, float l, Guid g);
  int SetChannelVolumeLevelScalar(uint c, float l, Guid g);
  int GetChannelVolumeLevel(uint c, out float l);
  int GetChannelVolumeLevelScalar(uint c, out float l);
  int SetMute([MarshalAs(UnmanagedType.Bool)] bool m, Guid g);
}
[Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
public interface IMMDevice {
  int Activate(ref Guid iid, uint clsctx, IntPtr p, [MarshalAs(UnmanagedType.IUnknown)] out object o);
}
[Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
public interface IMMDeviceEnumerator {
  int EnumAudioEndpoints(int dataFlow, uint stateMask, out IntPtr devices);
  int GetDefaultAudioEndpoint(int dataFlow, int role, out IMMDevice dev);
}
[ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] public class MMDeviceEnumerator {}
public static class A {
  public static void Set(bool m) {
    var e = (IMMDeviceEnumerator)(new MMDeviceEnumerator());
    IMMDevice d; e.GetDefaultAudioEndpoint(0, 1, out d);
    Guid iid = typeof(IAudioEndpointVolume).GUID; object o;
    d.Activate(ref iid, 1, IntPtr.Zero, out o);
    var v = (IAudioEndpointVolume)o; v.SetMute(m, Guid.Empty);
  }
}
"#;

#[cfg(windows)]
const HOSTS_BEGIN: &str = "# StudentGuard block begin";
#[cfg(windows)]
const HOSTS_END: &str = "# StudentGuard block end";

/// 从网址/片段提取域名（用于 hosts sinkhole）。
pub fn extract_domain(entry: &str) -> Option<String> {
    let s = entry.trim().to_lowercase();
    if s.is_empty() {
        return None;
    }
    let s = s
        .strip_prefix("http://")
        .or_else(|| s.strip_prefix("https://"))
        .unwrap_or(&s);
    let host = s.split('/').next()?.split(':').next()?.trim();
    if host.is_empty() {
        None
    } else {
        Some(host.to_string())
    }
}

/// 同步 hosts 黑名单 sinkhole（127.0.0.1/::1 → 阻断）。空列表=清除托管段。
/// 仅改写标记段，保留用户原有 hosts。需管理员写权限。
pub fn apply_hosts_blocklist(domains: &[String]) -> bool {
    #[cfg(windows)]
    {
        let p = std::path::Path::new(r"C:\Windows\System32\drivers\etc\hosts");
        let Ok(orig) = std::fs::read_to_string(p) else {
            return false;
        };
        let mut out = String::new();
        let mut in_block = false;
        for line in orig.lines() {
            let t = line.trim();
            if t == HOSTS_BEGIN {
                in_block = true;
                continue;
            }
            if t == HOSTS_END {
                in_block = false;
                continue;
            }
            if !in_block {
                out.push_str(line);
                out.push('\n');
            }
        }
        if !domains.is_empty() {
            out.push_str(HOSTS_BEGIN);
            out.push('\n');
            for d in domains {
                out.push_str(&format!("127.0.0.1 {d}\n"));
                out.push_str(&format!("::1 {d}\n"));
            }
            out.push_str(HOSTS_END);
            out.push('\n');
        }
        if std::fs::write(p, out).is_err() {
            return false;
        }
        let _ = std::process::Command::new("ipconfig")
            .arg("/flushdns")
            .status();
        true
    }
    #[cfg(not(windows))]
    {
        let _ = domains;
        false
    }
}

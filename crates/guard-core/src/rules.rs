//! 白/黑名单匹配、系统进程保护与宽限期判定（纯逻辑）。
use crate::types::Config;

/// 受保护系统进程基名（永不终止）。
const PROTECTED: &[&str] = &[
    "system",
    "system idle process",
    "registry",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "winlogon.exe",
    "services.exe",
    "lsass.exe",
    "svchost.exe",
    "fontdrvhost.exe",
    "dwm.exe",
    "explorer.exe",
    "taskhostw.exe",
    "sihost.exe",
    "ctfmon.exe",
    "conhost.exe",
    "dllhost.exe",
    "wmiprvse.exe",
    "spoolsv.exe",
    "searchindexer.exe",
    "securityhealthservice.exe",
    "securityhealthsystray.exe",
    "msmpeng.exe",
    "nissrv.exe",
    "audiodg.exe",
    "lsaiso.exe",
    "runtimebroker.exe",
    "shellexperiencehost.exe",
    "startmenuexperiencehost.exe",
    "textinputhost.exe",
    "applicationframehost.exe",
    "systemsettings.exe",
    "lockapp.exe",
    "logonui.exe",
    "userinit.exe",
    "trustedinstaller.exe",
    "tiworker.exe",
    "studentguard.exe",
];

fn basename(s: &str) -> &str {
    s.rsplit(['/', '\\']).next().unwrap_or(s)
}

/// 去掉尾部 ".exe" 以便跨平台比对（Windows 带扩展名，macOS ps 不带）。
fn stem(s: &str) -> &str {
    s.strip_suffix(".exe").unwrap_or(s)
}

/// 是否受保护系统进程（或守护自身）。
pub fn is_protected(name: &str) -> bool {
    let n = name.to_lowercase();
    let base = basename(&n);
    PROTECTED.contains(&base) || PROTECTED.contains(&n.as_str())
}

/// 匹配键与进程名/路径比对（不区分大小写，支持基名）。
pub fn matches_key(key: &str, name: &str, path: Option<&str>) -> bool {
    let k = key.to_lowercase();
    let n = name.to_lowercase();
    let nbase = basename(&n);
    let kbase = basename(&k);
    if k == n || k == nbase || kbase == nbase || stem(kbase) == stem(nbase) {
        return true;
    }
    if let Some(p) = path {
        let pl = p.to_lowercase();
        if pl == k || basename(&pl) == kbase {
            return true;
        }
    }
    false
}

/// 管控判定结果。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Allow,
    Kill,
    Protected,
}

/// 给定进程与已经过宽限秒数，判定是否终止。
/// 黑白名单同时启用时，冲突以黑名单为准（先判黑名单）。
pub fn evaluate(cfg: &Config, name: &str, path: Option<&str>, grace_elapsed_sec: u64) -> Verdict {
    if is_protected(name) {
        return Verdict::Protected;
    }
    if cfg.enforce_denylist && cfg.denylist.iter().any(|k| matches_key(k, name, path)) {
        return Verdict::Kill;
    }
    if cfg.enforce_whitelist {
        let allowed = cfg.whitelist.iter().any(|k| matches_key(k, name, path));
        if allowed {
            return Verdict::Allow;
        }
        return if grace_elapsed_sec >= cfg.whitelist_grace_sec {
            Verdict::Kill
        } else {
            Verdict::Allow
        };
    }
    Verdict::Allow
}

/// 学生模式防篡改：能结束/绕过守护或卸载的管理工具，一律阻断（不受白名单豁免）。
const STUDENT_BLOCKED: &[&str] = &[
    "taskmgr.exe",
    "resmon.exe",
    "procexp.exe",
    "procexp64.exe",
    "processhacker.exe",
    "regedit.exe",
    "msconfig.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "control.exe",
    "systemsettings.exe",
    "mmc.exe",
    "wmic.exe",
    "taskkill.exe",
    "tskill.exe",
    "computerdefaults.exe",
    "applicationframehost.exe",
];

/// 是否学生模式防篡改阻断对象。
pub fn student_blocked(name: &str) -> bool {
    let n = name.to_lowercase();
    let base = basename(&n);
    STUDENT_BLOCKED.contains(&base) || STUDENT_BLOCKED.contains(&n.as_str())
}

/// 网址是否违禁：黑名单/关键词命中，或「只允许白名单」时非白名单。
pub fn url_blocked(cfg: &Config, url: &str, title: &str) -> bool {
    if !cfg.enforce_url_filter {
        return false;
    }
    let u = url.to_lowercase();
    let t = title.to_lowercase();
    let hit = |list: &[String]| {
        list.iter().any(|k| {
            let k = k.to_lowercase();
            !k.is_empty() && (u.contains(&k) || t.contains(&k))
        })
    };
    if hit(&cfg.url_blacklist) || hit(&cfg.url_keywords) {
        return true;
    }
    if cfg.url_whitelist_only && !hit(&cfg.url_whitelist) {
        return true;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn protects_system() {
        assert!(is_protected("csrss.exe"));
        assert!(is_protected("EXPLORER.EXE"));
        assert!(is_protected("C:\\Windows\\System32\\winlogon.exe"));
        assert!(is_protected("StudentGuard.exe"));
        assert!(!is_protected("notepad.exe"));
    }

    #[test]
    fn matches_basename_case_insensitive() {
        assert!(matches_key("notepad.exe", "NOTEPAD.EXE", None));
        assert!(matches_key("notepad.exe", "notepad", None));
        assert!(matches_key("C:\\Windows\\notepad.exe", "notepad.exe", None));
        assert!(!matches_key("chrome.exe", "notepad.exe", None));
    }

    #[test]
    fn whitelist_grace() {
        let cfg = Config {
            enforce_whitelist: true,
            whitelist_grace_sec: 5,
            ..Default::default()
        };
        // 非白名单：宽限期内放行，届满终止
        assert_eq!(evaluate(&cfg, "game.exe", None, 2), Verdict::Allow);
        assert_eq!(evaluate(&cfg, "game.exe", None, 5), Verdict::Kill);
        // 白名单放行
        assert_eq!(evaluate(&cfg, "chrome.exe", None, 99), Verdict::Allow);
        // 系统进程豁免
        assert_eq!(evaluate(&cfg, "csrss.exe", None, 99), Verdict::Protected);
    }

    #[test]
    fn denylist_kills() {
        let cfg = Config {
            enforce_denylist: true,
            denylist: vec!["game.exe".into()],
            ..Default::default()
        };
        assert_eq!(evaluate(&cfg, "game.exe", None, 0), Verdict::Kill);
        assert_eq!(evaluate(&cfg, "chrome.exe", None, 0), Verdict::Allow);
    }

    #[test]
    fn blacklist_overrides_whitelist() {
        // 黑白名单同时启用，同一应用冲突时以黑名单为准
        let cfg = Config {
            enforce_whitelist: true,
            enforce_denylist: true,
            whitelist: vec!["game.exe".into(), "chrome.exe".into()],
            denylist: vec!["game.exe".into()],
            whitelist_grace_sec: 0,
            ..Default::default()
        };
        assert_eq!(evaluate(&cfg, "game.exe", None, 0), Verdict::Kill);
        assert_eq!(evaluate(&cfg, "chrome.exe", None, 0), Verdict::Allow);
        // 黑名单关闭后白名单恢复放行
        let off = Config {
            enforce_denylist: false,
            ..cfg
        };
        assert_eq!(evaluate(&off, "game.exe", None, 0), Verdict::Allow);
    }

    #[test]
    fn url_filter_blacklist_keyword_whitelist_only() {
        let cfg = Config {
            enforce_url_filter: true,
            url_blacklist: vec!["bad.com".into()],
            url_keywords: vec!["赌".into()],
            url_whitelist: vec!["good.com".into()],
            ..Default::default()
        };
        assert!(url_blocked(&cfg, "https://bad.com/x", ""));
        assert!(url_blocked(&cfg, "https://x.com", "赌博"));
        assert!(!url_blocked(&cfg, "https://good.com", ""));
        let only = Config {
            url_whitelist_only: true,
            ..cfg.clone()
        };
        assert!(url_blocked(&only, "https://other.com", ""));
        assert!(!url_blocked(&only, "https://good.com", ""));
        let off = Config {
            enforce_url_filter: false,
            ..cfg
        };
        assert!(!url_blocked(&off, "https://bad.com", ""));
    }
}

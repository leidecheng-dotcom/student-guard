//! guard-store：SQLite 持久化（config/规则/使用/网址/截屏/强制事件）+ 保留清理 + 密码哈希。
#![allow(clippy::module_name_repetitions)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]

use chrono::Utc;
use guard_core::types::{AppRule, Config, RuleMode};
use rusqlite::{Connection, params};
use sha2::{Digest, Sha256};

/// 存储错误。
#[derive(Debug, thiserror::Error)]
pub enum StoreError {
    #[error("sqlite: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, StoreError>;

/// 网址记录。
#[derive(Clone, Debug, serde::Serialize)]
pub struct UrlRecord {
    pub id: i64,
    pub ts: i64,
    pub url: String,
    pub title: String,
    pub browser: String,
    pub blocked: bool,
}

/// 截屏索引。
#[derive(Clone, Debug, serde::Serialize)]
pub struct ShotRecord {
    pub id: i64,
    pub ts: i64,
    pub path: String,
    pub width: u32,
    pub height: u32,
}

/// 强制事件。
#[derive(Clone, Debug, serde::Serialize)]
pub struct EnforceEvent {
    pub id: i64,
    pub ts: i64,
    pub kind: String,
    pub target: String,
    pub reason: String,
}

/// 使用段记录。
#[derive(Clone, Debug, serde::Serialize)]
pub struct UsageRecord {
    pub id: i64,
    pub ts: i64,
    pub app: String,
    pub title: String,
    pub duration_sec: u64,
}

/// `SQLite` 存储。
pub struct Store {
    conn: Connection,
}

fn now_ts() -> i64 {
    Utc::now().timestamp()
}

/// 密码哈希（`sha256` hex）。
#[must_use]
pub fn hash_password(pw: &str) -> String {
    let mut h = Sha256::new();
    h.update(pw.as_bytes());
    hex::encode(h.finalize())
}

impl Store {
    /// 打开（或创建）数据库文件并迁移。
    pub fn open(path: &str) -> Result<Self> {
        let conn = Connection::open(path)?;
        let s = Self { conn };
        s.migrate()?;
        Ok(s)
    }

    /// 内存库（测试用）。
    pub fn in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let s = Self { conn };
        s.migrate()?;
        Ok(s)
    }

    fn migrate(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS config (id INTEGER PRIMARY KEY CHECK(id=1), json TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS app_rule (id TEXT PRIMARY KEY, match_key TEXT NOT NULL, mode TEXT NOT NULL, enabled INTEGER NOT NULL, schedule TEXT NOT NULL DEFAULT '[]');
            CREATE TABLE IF NOT EXISTS usage_event (id INTEGER PRIMARY KEY AUTOINCREMENT, ts INTEGER NOT NULL, app TEXT NOT NULL, title TEXT NOT NULL, duration_sec INTEGER NOT NULL, afk INTEGER NOT NULL DEFAULT 0);
            CREATE TABLE IF NOT EXISTS url_log (id INTEGER PRIMARY KEY AUTOINCREMENT, ts INTEGER NOT NULL, url TEXT NOT NULL, title TEXT NOT NULL DEFAULT '', browser TEXT NOT NULL DEFAULT '', blocked INTEGER NOT NULL DEFAULT 0, UNIQUE(url, ts));
            CREATE TABLE IF NOT EXISTS screenshot (id INTEGER PRIMARY KEY AUTOINCREMENT, ts INTEGER NOT NULL, path TEXT NOT NULL, width INTEGER NOT NULL, height INTEGER NOT NULL);
            CREATE TABLE IF NOT EXISTS enforce_event (id INTEGER PRIMARY KEY AUTOINCREMENT, ts INTEGER NOT NULL, kind TEXT NOT NULL, target TEXT NOT NULL DEFAULT '', reason TEXT NOT NULL DEFAULT '');
            CREATE INDEX IF NOT EXISTS idx_url_ts ON url_log(ts);
            CREATE INDEX IF NOT EXISTS idx_shot_ts ON screenshot(ts);
            CREATE INDEX IF NOT EXISTS idx_usage_ts ON usage_event(ts);
            ",
        )?;
        Ok(())
    }

    // ---- config ----
    pub fn load_config(&self) -> Result<Config> {
        let mut stmt = self.conn.prepare("SELECT json FROM config WHERE id=1")?;
        let mut rows = stmt.query([])?;
        if let Some(row) = rows.next()? {
            let json: String = row.get(0)?;
            Ok(serde_json::from_str(&json)?)
        } else {
            Ok(Config::default())
        }
    }

    pub fn save_config(&self, cfg: &Config) -> Result<()> {
        let json = serde_json::to_string(cfg)?;
        self.conn.execute(
            "INSERT INTO config(id,json) VALUES(1,?1) ON CONFLICT(id) DO UPDATE SET json=?1",
            params![json],
        )?;
        Ok(())
    }

    // ---- password ----
    pub fn set_password(&self, pw: &str) -> Result<()> {
        let mut cfg = self.load_config()?;
        cfg.password_hash = if pw.is_empty() {
            String::new()
        } else {
            hash_password(pw)
        };
        self.save_config(&cfg)
    }

    pub fn check_password(&self, pw: &str) -> Result<bool> {
        let cfg = self.load_config()?;
        if cfg.password_hash.is_empty() {
            return Ok(true);
        }
        Ok(hash_password(pw) == cfg.password_hash)
    }

    pub fn has_password(&self) -> Result<bool> {
        Ok(!self.load_config()?.password_hash.is_empty())
    }

    // ---- rules ----
    pub fn upsert_rule(&self, r: &AppRule, schedule_json: &str) -> Result<()> {
        let mode = match r.mode {
            RuleMode::Allow => "allow",
            RuleMode::Deny => "deny",
        };
        self.conn.execute(
            "INSERT INTO app_rule(id,match_key,mode,enabled,schedule) VALUES(?1,?2,?3,?4,?5)
             ON CONFLICT(id) DO UPDATE SET match_key=?2,mode=?3,enabled=?4,schedule=?5",
            params![r.id, r.match_key, mode, i64::from(r.enabled), schedule_json],
        )?;
        Ok(())
    }

    pub fn list_rules(&self) -> Result<Vec<AppRule>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id,match_key,mode,enabled FROM app_rule")?;
        let rows = stmt.query_map([], |row| {
            let mode: String = row.get(2)?;
            Ok(AppRule {
                id: row.get(0)?,
                match_key: row.get(1)?,
                mode: if mode == "allow" {
                    RuleMode::Allow
                } else {
                    RuleMode::Deny
                },
                enabled: row.get::<_, i64>(3)? != 0,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn delete_rule(&self, id: &str) -> Result<()> {
        self.conn
            .execute("DELETE FROM app_rule WHERE id=?1", params![id])?;
        Ok(())
    }

    // ---- usage ----
    pub fn insert_usage(&self, app: &str, title: &str, duration_sec: u64, afk: bool) -> Result<()> {
        self.conn.execute(
            "INSERT INTO usage_event(ts,app,title,duration_sec,afk) VALUES(?1,?2,?3,?4,?5)",
            params![
                now_ts(),
                app,
                title,
                i64::try_from(duration_sec).unwrap_or(i64::MAX),
                i64::from(afk)
            ],
        )?;
        Ok(())
    }

    pub fn list_usage(&self, limit: u32) -> Result<Vec<UsageRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,ts,app,title,duration_sec FROM usage_event ORDER BY ts DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok(UsageRecord {
                id: row.get(0)?,
                ts: row.get(1)?,
                app: row.get(2)?,
                title: row.get(3)?,
                duration_sec: u64::try_from(row.get::<_, i64>(4)?.max(0)).unwrap_or(0),
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    // ---- url ----
    pub fn insert_url(
        &self,
        ts: i64,
        url: &str,
        title: &str,
        browser: &str,
        blocked: bool,
    ) -> Result<bool> {
        let n = self.conn.execute(
            "INSERT OR IGNORE INTO url_log(ts,url,title,browser,blocked) VALUES(?1,?2,?3,?4,?5)",
            params![ts, url, title, browser, i64::from(blocked)],
        )?;
        Ok(n > 0)
    }

    pub fn list_urls(&self, keyword: &str, limit: u32) -> Result<Vec<UrlRecord>> {
        let like = format!("%{keyword}%");
        let mut stmt = self.conn.prepare(
            "SELECT id,ts,url,title,browser,blocked FROM url_log
             WHERE (?1='' OR url LIKE ?1 OR title LIKE ?1) ORDER BY ts DESC LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![like, limit], |row| {
            Ok(UrlRecord {
                id: row.get(0)?,
                ts: row.get(1)?,
                url: row.get(2)?,
                title: row.get(3)?,
                browser: row.get(4)?,
                blocked: row.get::<_, i64>(5)? != 0,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn cleanup_urls(&self, keep_days: u32) -> Result<usize> {
        let cutoff = now_ts() - i64::from(keep_days) * 86400;
        Ok(self
            .conn
            .execute("DELETE FROM url_log WHERE ts < ?1", params![cutoff])?)
    }

    // ---- screenshot ----
    pub fn insert_shot(&self, path: &str, width: u32, height: u32) -> Result<()> {
        self.conn.execute(
            "INSERT INTO screenshot(ts,path,width,height) VALUES(?1,?2,?3,?4)",
            params![now_ts(), path, width, height],
        )?;
        Ok(())
    }

    pub fn list_shots(&self, limit: u32) -> Result<Vec<ShotRecord>> {
        let mut stmt = self
            .conn
            .prepare("SELECT id,ts,path,width,height FROM screenshot ORDER BY ts DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok(ShotRecord {
                id: row.get(0)?,
                ts: row.get(1)?,
                path: row.get(2)?,
                width: row.get(3)?,
                height: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn cleanup_shots(&self, keep_days: u32) -> Result<Vec<String>> {
        let cutoff = now_ts() - i64::from(keep_days) * 86400;
        let mut stmt = self
            .conn
            .prepare("SELECT path FROM screenshot WHERE ts < ?1")?;
        let paths: Vec<String> = stmt
            .query_map(params![cutoff], |row| row.get(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        self.conn
            .execute("DELETE FROM screenshot WHERE ts < ?1", params![cutoff])?;
        Ok(paths)
    }

    /// 清空全部网址记录。
    pub fn clear_urls(&self) -> Result<usize> {
        Ok(self.conn.execute("DELETE FROM url_log", [])?)
    }

    /// 清空全部截屏索引，返回被删文件路径。
    pub fn clear_shots(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare("SELECT path FROM screenshot")?;
        let paths: Vec<String> = stmt
            .query_map([], |row| row.get(0))?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        self.conn.execute("DELETE FROM screenshot", [])?;
        Ok(paths)
    }

    // ---- enforce events ----
    pub fn insert_event(&self, kind: &str, target: &str, reason: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO enforce_event(ts,kind,target,reason) VALUES(?1,?2,?3,?4)",
            params![now_ts(), kind, target, reason],
        )?;
        Ok(())
    }

    pub fn list_events(&self, limit: u32) -> Result<Vec<EnforceEvent>> {
        let mut stmt = self.conn.prepare(
            "SELECT id,ts,kind,target,reason FROM enforce_event ORDER BY ts DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit], |row| {
            Ok(EnforceEvent {
                id: row.get(0)?,
                ts: row.get(1)?,
                kind: row.get(2)?,
                target: row.get(3)?,
                reason: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip() {
        let s = Store::in_memory().unwrap();
        let cfg = Config {
            daily_limit_minutes: 90,
            ..Default::default()
        };
        s.save_config(&cfg).unwrap();
        assert_eq!(s.load_config().unwrap().daily_limit_minutes, 90);
    }

    #[test]
    fn password_hash_only() {
        let s = Store::in_memory().unwrap();
        s.set_password("secret").unwrap();
        assert!(s.has_password().unwrap());
        assert!(!s.load_config().unwrap().password_hash.contains("secret"));
        assert!(s.check_password("secret").unwrap());
        assert!(!s.check_password("wrong").unwrap());
    }

    #[test]
    fn no_password_allows() {
        let s = Store::in_memory().unwrap();
        assert!(s.check_password("anything").unwrap());
    }

    #[test]
    fn url_dedup_and_cleanup() {
        let s = Store::in_memory().unwrap();
        let now = now_ts();
        assert!(
            s.insert_url(now, "https://a.com", "A", "Chrome", false)
                .unwrap()
        );
        assert!(
            !s.insert_url(now, "https://a.com", "A", "Chrome", false)
                .unwrap()
        ); // 去重
        assert!(
            s.insert_url(now, "https://b.com", "B", "Edge", false)
                .unwrap()
        );
        assert_eq!(s.list_urls("", 10).unwrap().len(), 2);
        assert_eq!(s.list_urls("b.com", 10).unwrap().len(), 1);
        // 过期清理：插入一条很旧的
        s.insert_url(now - 100 * 86400, "https://old.com", "O", "Chrome", false)
            .unwrap();
        let removed = s.cleanup_urls(7).unwrap();
        assert_eq!(removed, 1);
        assert_eq!(s.list_urls("", 10).unwrap().len(), 2);
    }

    #[test]
    fn rule_crud() {
        let s = Store::in_memory().unwrap();
        let r = AppRule {
            id: "r1".into(),
            match_key: "game.exe".into(),
            mode: RuleMode::Deny,
            enabled: true,
        };
        s.upsert_rule(&r, "[]").unwrap();
        assert_eq!(s.list_rules().unwrap().len(), 1);
        s.delete_rule("r1").unwrap();
        assert_eq!(s.list_rules().unwrap().len(), 0);
    }

    #[test]
    fn shot_and_events() {
        let s = Store::in_memory().unwrap();
        s.insert_shot("/tmp/a.jpg", 1920, 1080).unwrap();
        assert_eq!(s.list_shots(10).unwrap().len(), 1);
        s.insert_event("kill", "game.exe", "非白名单").unwrap();
        assert_eq!(s.list_events(10).unwrap()[0].kind, "kill");
    }
}

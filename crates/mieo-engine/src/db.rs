//! SQLite persistence: schema, migrations, and typed accessors.
//! All state (downloads, queues, segments, settings, history) survives restarts.

use rusqlite::{params, Connection};
use crate::error::Result;

pub const SCHEMA_VERSION: i64 = 1;

pub const MIGRATION_V1: &str = r#"
CREATE TABLE IF NOT EXISTS downloads (
    id TEXT PRIMARY KEY,
    url TEXT NOT NULL,
    final_url TEXT,
    filename TEXT NOT NULL,
    save_dir TEXT NOT NULL,
    category TEXT,
    queue_id TEXT,
    priority INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'pending',   -- pending, probing, downloading, paused, merging, completed, failed, cancelled, needs_refresh
    error TEXT,
    total_size INTEGER,
    downloaded INTEGER NOT NULL DEFAULT 0,
    supports_range INTEGER NOT NULL DEFAULT 0,
    segments_count INTEGER NOT NULL DEFAULT 1,
    speed_limit INTEGER,                       -- bytes/sec, NULL = unlimited
    sha256_expected TEXT,
    headers_json TEXT,                          -- extra request headers (cookies etc.)
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    completed_at INTEGER
);
CREATE TABLE IF NOT EXISTS download_segments (
    download_id TEXT NOT NULL,
    idx INTEGER NOT NULL,
    start INTEGER NOT NULL,
    end INTEGER NOT NULL,                       -- inclusive
    downloaded INTEGER NOT NULL DEFAULT 0,
    state TEXT NOT NULL DEFAULT 'pending',      -- pending, active, done
    PRIMARY KEY (download_id, idx)
);
CREATE TABLE IF NOT EXISTS queues (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    concurrency INTEGER NOT NULL DEFAULT 2,
    sequential INTEGER NOT NULL DEFAULT 1,      -- 1 = start next automatically when one finishes
    speed_limit INTEGER,
    max_retries INTEGER NOT NULL DEFAULT 3,
    retry_wait_secs INTEGER NOT NULL DEFAULT 10,
    save_dir TEXT,
    scheduled_at INTEGER,                        -- unix ts; NULL = manual
    next_queue_id TEXT,                          -- chain: queue to start when this finishes
    on_finish TEXT NOT NULL DEFAULT 'notify',   -- notify, exit_app, shutdown_pc
    state TEXT NOT NULL DEFAULT 'stopped',      -- stopped, running, paused, done
    created_at INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS queue_items (
    queue_id TEXT NOT NULL,
    download_id TEXT NOT NULL,
    position INTEGER NOT NULL,
    PRIMARY KEY (queue_id, download_id)
);
CREATE TABLE IF NOT EXISTS categories (
    name TEXT PRIMARY KEY,
    extensions TEXT NOT NULL,                   -- comma separated, lowercase, no dot
    folder TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS schedules (
    id TEXT PRIMARY KEY,
    queue_id TEXT,
    download_id TEXT,
    start_at INTEGER NOT NULL,
    stop_at INTEGER,
    repeat_days TEXT,                            -- e.g. "sat,sun" or NULL
    enabled INTEGER NOT NULL DEFAULT 1
);
CREATE TABLE IF NOT EXISTS app_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS download_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    download_id TEXT,
    url TEXT NOT NULL,
    filename TEXT NOT NULL,
    total_size INTEGER,
    event TEXT NOT NULL,                        -- added, started, paused, resumed, completed, failed, cancelled, deleted
    detail TEXT,
    ts INTEGER NOT NULL
);
CREATE TABLE IF NOT EXISTS retry_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    download_id TEXT NOT NULL,
    attempt INTEGER NOT NULL,
    error TEXT,
    ts INTEGER NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_downloads_status ON downloads(status);
CREATE INDEX IF NOT EXISTS idx_history_ts ON download_history(ts);
"#;

pub fn now_ts() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub struct Db {
    pub conn: Connection,
}

impl Db {
    pub fn open(path: &std::path::Path) -> Result<Db> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path)?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA foreign_keys=ON;")?;
        let db = Db { conn };
        db.migrate()?;
        Ok(db)
    }

    fn migrate(&self) -> Result<()> {
        let v: i64 = self.conn.query_row(
            "SELECT COALESCE((SELECT CAST(value AS INTEGER) FROM app_settings WHERE key='schema_version'), 0)",
            [], |r| r.get(0)).unwrap_or(0);
        if v < 1 {
            self.conn.execute_batch(MIGRATION_V1)?;
            self.conn.execute(
                "INSERT OR REPLACE INTO app_settings(key, value) VALUES('schema_version','1')", [])?;
        }
        Ok(())
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.conn.execute("INSERT OR REPLACE INTO app_settings(key,value) VALUES(?1,?2)",
            params![key, value])?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let mut stmt = self.conn.prepare("SELECT value FROM app_settings WHERE key=?1")?;
        let mut rows = stmt.query(params![key])?;
        Ok(rows.next()?.map(|r| r.get(0)).transpose()?)
    }

    pub fn log_history(&self, download_id: Option<&str>, url: &str, filename: &str,
                       total_size: Option<i64>, event: &str, detail: Option<&str>) -> Result<()> {
        self.conn.execute(
            "INSERT INTO download_history(download_id,url,filename,total_size,event,detail,ts)
             VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![download_id, url, filename, total_size, event, detail, now_ts()])?;
        Ok(())
    }

    /// Downloads that were mid-flight when the app last closed: need recovery on startup.
    pub fn recoverable_downloads(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT id FROM downloads WHERE status IN ('downloading','probing','merging')")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for r in rows { out.push(r?); }
        // Crash-safe: mark them paused so the recovery manager can resume deliberately.
        self.conn.execute(
            "UPDATE downloads SET status='paused', updated_at=?1
             WHERE status IN ('downloading','probing','merging')", params![now_ts()])?;
        // Segments marked active but orphaned by the crash keep their byte counts.
        self.conn.execute("UPDATE download_segments SET state='pending' WHERE state='active'", [])?;
        Ok(out)
    }
}

/// Default category set per the spec (documents, images, video, audio, programs, archives, other).
pub fn seed_default_categories(db: &Db) -> Result<()> {
    let defaults = [
        ("مستندات", "pdf,doc,docx,xls,xlsx,ppt,pptx,txt,odt", "Documents"),
        ("صور", "jpg,jpeg,png,webp,gif,bmp,svg,ico", "Images"),
        ("فيديو", "mp4,mkv,avi,mov,wmv,flv,webm,m3u8", "Video"),
        ("صوت", "mp3,wav,m4a,ogg,flac,aac", "Audio"),
        ("برامج", "exe,msi,msix,appx", "Programs"),
        ("مضغوطات", "zip,rar,7z,tar,gz,bz2", "Archives"),
        ("أخرى", "", "Other"),
    ];
    for (name, exts, folder) in defaults {
        db.conn.execute(
            "INSERT OR IGNORE INTO categories(name, extensions, folder) VALUES(?1,?2,?3)",
            params![name, exts, folder])?;
    }
    Ok(())
}

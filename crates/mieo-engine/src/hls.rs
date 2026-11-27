//! Plain HLS: parse an m3u8 playlist, download segments with resume, produce one .ts file.
//! Encrypted streams (EXT-X-KEY) and DRM are refused honestly. Master playlists are
//! refused with guidance (pick a variant playlist).

use std::io::Read;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crate::db::{now_ts, Db};
use crate::error::{EngineError, Result};
use crate::probe::http_agent;
use crate::speed::SpeedLimiter;

pub struct HlsPlaylist {
    pub segment_urls: Vec<String>,
    pub encrypted: bool,
}

pub fn human_bytes(n: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 { v /= 1024.0; i += 1; }
    format!("{v:.1} {}", U[i])
}

pub fn parse_playlist(url: &str, extra_headers: &[(String, String)]) -> Result<HlsPlaylist> {
    let agent = http_agent();
    let mut req = agent.get(url);
    for (k, v) in extra_headers { req = req.header(k, v); }
    let mut resp = req.call().map_err(crate::error::EngineError::from)?;
    let body = resp.body_mut().read_to_string().map_err(|e| EngineError::Network(e.to_string()))?;
    if !body.starts_with("#EXTM3U") {
        return Err(EngineError::Other("الملف ليس قائمة HLS صالحة".into()));
    }
    let base = url::Url::parse(url).map_err(|_| EngineError::InvalidUrl(url.into()))?;
    let mut segment_urls = Vec::new();
    let mut encrypted = false;
    for line in body.lines() {
        let line = line.trim();
        if line.starts_with("#EXT-X-KEY") || line.starts_with("#EXT-X-SESSION-KEY") {
            encrypted = true;
        } else if line.starts_with("#EXT-X-STREAM-INF") {
            return Err(EngineError::Other(
                "قائمة HLS رئيسية بعدة جودات؛ اختر رابط الجودة المباشر (m3u8 فرعي)".into()));
        } else if !line.is_empty() && !line.starts_with('#') {
            if let Ok(abs) = base.join(line) {
                segment_urls.push(abs.to_string());
            }
        }
    }
    if segment_urls.is_empty() {
        return Err(EngineError::Other("القائمة لا تحتوي مقاطع".into()));
    }
    Ok(HlsPlaylist { segment_urls, encrypted })
}

pub struct HlsTask<'a> {
    pub db_path: &'a Path,
    pub id: &'a str,
    pub url: &'a str,
    pub save_dir: &'a Path,
    pub filename: String,
    pub extra_headers: &'a [(String, String)],
    pub limiter: SpeedLimiter,
    pub pause: Arc<AtomicBool>,
    pub cancel: Arc<AtomicBool>,
}

/// Download every segment in order into one growing part file, checkpointing each
/// finished segment in SQLite so resume skips completed ones. Final output: one .ts.
pub fn download_hls(t: &HlsTask) -> Result<PathBuf> {
    let playlist = parse_playlist(t.url, t.extra_headers)?;
    if playlist.encrypted {
        return Err(EngineError::Other(
            "البث مشفّر (EXT-X-KEY) — لا يدعم البرنامج فك التشفير أو تجاوز الحماية".into()));
    }
    let db = Db::open(t.db_path)?;
    let total_segs = playlist.segment_urls.len();
    let filename = if t.filename.is_empty() { "video.ts".to_string() } else { t.filename.clone() };
    let part = t.save_dir.join(format!("{filename}.mieo-hls-part"));
    let agent = http_agent();

    // How many segments are already done (from an earlier interrupted run)?
    let done_already: i64 = db.conn.query_row(
        "SELECT COUNT(*) FROM download_segments WHERE download_id=?1 AND state='done'",
        rusqlite::params![t.id], |r| r.get(0)).unwrap_or(0);
    let start_idx = (done_already as usize).min(total_segs);
    if start_idx == 0 { std::fs::remove_file(&part).ok(); } // stale part from an older playlist

    db.conn.execute(
        "UPDATE downloads SET status='downloading', filename=?1, total_size=NULL, updated_at=?2 WHERE id=?3",
        rusqlite::params![filename, now_ts(), t.id])?;

    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&part)?;
    let mut buf = vec![0u8; crate::download::CHUNK];
    let mut total_bytes: u64 = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);

    for (i, seg_url) in playlist.segment_urls.iter().enumerate().skip(start_idx) {
        if t.pause.load(Ordering::SeqCst) || t.cancel.load(Ordering::SeqCst) {
            db.conn.execute("UPDATE downloads SET status='paused', downloaded=?1, updated_at=?2 WHERE id=?3",
                rusqlite::params![total_bytes as i64, now_ts(), t.id])?;
            return Err(EngineError::Cancelled);
        }
        let mut req = agent.get(seg_url);
        for (k, v) in t.extra_headers { req = req.header(k, v); }
        let mut resp = req.call().map_err(crate::error::EngineError::from)?;
        let mut body = resp.body_mut().as_reader();
        let mut seg_bytes = 0u64;
        loop {
            let n = match body.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) => return Err(EngineError::Io(e)),
            };
            t.limiter.acquire(n, &|| t.pause.load(Ordering::SeqCst) || t.cancel.load(Ordering::SeqCst))?;
            file.write_all(&buf[..n])?;
            seg_bytes += n as u64;
            total_bytes += n as u64;
        }
        file.flush()?;
        db.conn.execute(
            "INSERT OR REPLACE INTO download_segments(download_id, idx, start, end, downloaded, state)
             VALUES(?1,?2,0,0,?3,'done')",
            rusqlite::params![t.id, i as i64, seg_bytes as i64])?;
        db.conn.execute("UPDATE downloads SET downloaded=?1, updated_at=?2 WHERE id=?3",
            rusqlite::params![total_bytes as i64, now_ts(), t.id])?;
    }

    let final_path = {
        let desired = t.save_dir.join(&filename);
        if desired.exists() {
            let stem = desired.file_stem().and_then(|s| s.to_str()).unwrap_or("video");
            t.save_dir.join(format!("{stem} (1).ts"))
        } else { desired }
    };
    std::fs::rename(&part, &final_path)?;
    db.conn.execute(
        "UPDATE downloads SET status='completed', downloaded=?1, completed_at=?2, updated_at=?2 WHERE id=?3",
        rusqlite::params![total_bytes as i64, now_ts(), t.id])?;
    db.log_history(Some(t.id), t.url, &filename, Some(total_bytes as i64), "completed", Some("hls"))?;
    Ok(final_path)
}

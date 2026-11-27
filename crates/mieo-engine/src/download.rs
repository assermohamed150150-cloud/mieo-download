//! Download task: probe -> segment plan -> parallel ranged GETs -> merge -> verify.
//! Segments write to independent .mieo-part files; state is checkpointed to SQLite so
//! pause, app close, or a reboot can resume from the last saved byte.
//!
//! Server misbehavior is handled explicitly:
//! - A server that advertises ranges but answers 200 with the full body falls back to
//!   a single-stream download instead of corrupting the file.
//! - A 206 whose Content-Range does not match the request is an error, never merged.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use rusqlite::params;

use crate::db::{now_ts, Db};
use crate::error::{EngineError, Result};
use crate::probe::{http_agent, probe};
use crate::speed::SpeedLimiter;

pub const CHUNK: usize = 256 * 1024;

#[derive(Debug, Clone, serde::Serialize)]
pub struct Progress {
    pub download_id: String,
    pub downloaded: u64,
    pub total: Option<u64>,
    pub speed_bps: f64,
    pub status: String,
}

#[derive(Debug, Clone)]
pub struct SegmentPlan {
    pub idx: i64,
    pub start: u64,
    pub end: u64, // inclusive; u64::MAX = unknown length (single stream)
}

pub struct DownloadTask {
    pub db_path: PathBuf,
    pub id: String,
    pub url: String,
    pub filename: String,
    pub save_dir: PathBuf,
    pub segments_count: u32,
    pub speed_limit: Option<u64>,
    pub extra_headers: Vec<(String, String)>,
    pub sha256_expected: Option<String>,
    pub overwrite: bool,
    pub cancel: Arc<AtomicBool>,
    pub pause: Arc<AtomicBool>,
    pub limiter: SpeedLimiter,
    pub on_progress: Option<Box<dyn Fn(Progress) + Send + Sync>>,
}

/// Strip path traversal, control chars and Windows-unsafe/reserved names from a
/// server-supplied filename. The result is always a safe plain file name.
pub fn sanitize_filename(name: &str) -> String {
    let only_name = name.rsplit(['/', '\\']).next().unwrap_or("download.bin");
    let mut clean: String = only_name
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*'))
        .collect();
    let clean_trim = clean.trim().trim_matches('.').trim();
    clean = clean_trim.to_string();
    if clean.is_empty() { clean = "download.bin".into(); }
    // Windows reserved device names (with or without extension).
    let stem = clean.split('.').next().unwrap_or("").to_uppercase();
    const RESERVED: [&str; 22] = ["CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4",
        "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5",
        "LPT6", "LPT7", "LPT8", "LPT9"];
    if RESERVED.contains(&stem.as_str()) { clean = format!("_{clean}"); }
    if clean.chars().count() > 120 {
        let mut keep: String = clean.chars().take(100).collect();
        if let Some(pos) = clean.rfind('.') {
            keep.push_str(&clean[pos..].chars().take(20).collect::<String>());
        }
        clean = keep;
    }
    clean
}

fn part_path(save_dir: &Path, filename: &str, idx: i64) -> PathBuf {
    save_dir.join(format!("{filename}.mieo-part-{idx}"))
}

/// Never overwrite an existing file without consent: derive "name (1).ext".
fn unique_path(path: &Path) -> PathBuf {
    if !path.exists() { return path.to_path_buf(); }
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("file").to_string();
    let ext = path.extension().and_then(|s| s.to_str()).map(|e| format!(".{e}")).unwrap_or_default();
    let parent = path.parent().unwrap_or(Path::new("."));
    for i in 1..10_000 {
        let cand = parent.join(format!("{stem} ({i}){ext}"));
        if !cand.exists() { return cand; }
    }
    path.to_path_buf()
}

impl DownloadTask {
    fn db(&self) -> Result<Db> { Db::open(&self.db_path) }

    fn set_status(&self, status: &str, error: Option<&str>) -> Result<()> {
        let db = self.db()?;
        db.conn.execute(
            "UPDATE downloads SET status=?1, error=?2, updated_at=?3 WHERE id=?4",
            params![status, error, now_ts(), self.id])?;
        db.log_history(Some(&self.id), &self.url, &self.filename, None, status, error)?;
        Ok(())
    }

    /// Run the download to completion, pause, or failure. Safe to call again after pause/crash.
    pub fn run(mut self) -> Result<PathBuf> {
        self.pause.store(false, Ordering::SeqCst);
        self.cancel.store(false, Ordering::SeqCst);
        std::fs::create_dir_all(&self.save_dir)?;
        self.set_status("probing", None)?;

        // 1. Probe the URL (fresh metadata every run; also refreshes expired signed URLs
        //    when the caller passes an updated link). Cookies/Referer go to the probe too.
        let info = probe(&self.url, &self.extra_headers)?;
        if self.filename.is_empty() {
            self.filename = info.filename.clone().unwrap_or_else(|| "download.bin".to_string());
        }
        self.filename = sanitize_filename(&self.filename);
        let total = info.total_size;
        let ranged = info.supports_range && total.map(|t| t > CHUNK as u64).unwrap_or(false);

        // 2. Free disk space check before writing a byte.
        if let Some(size) = total {
            let free = fs2::available_space(&self.save_dir).unwrap_or(u64::MAX);
            if free < size {
                let err = format!(
                    "مساحة غير كافية: المتاح {} والملف {}",
                    crate::hls::human_bytes(free), crate::hls::human_bytes(size));
                self.set_status("failed", Some(&err))?;
                return Err(EngineError::Other(err));
            }
        }

        // 3. Segment plan.
        let n_segments = if ranged { self.segments_count.max(1) } else { 1 };
        let plan = self.load_or_plan_segments(total, n_segments, ranged)?;

        let db = self.db()?;
        db.conn.execute(
            "UPDATE downloads SET final_url=?1, filename=?2, total_size=?3, supports_range=?4,
             segments_count=?5, status='downloading', error=NULL, updated_at=?6 WHERE id=?7",
            params![info.final_url, self.filename, total.map(|t| t as i64), info.supports_range as i64,
                    plan.len() as i64, now_ts(), self.id])?;
        db.log_history(Some(&self.id), &self.url, &self.filename, total.map(|t| t as i64), "started", info.expiry_hint.as_deref())?;
        drop(db);

        // 4. Download segments in parallel. Falls back to single-stream if the server
        //    lies about range support (200 instead of 206).
        let range_ignored = self.download_segments(&plan, total)?;

        // 5. Pause/cancel checkpoints: parts stay on disk, DB holds byte counts.
        if self.cancel.load(Ordering::SeqCst) { return Err(EngineError::Cancelled); }
        if self.pause.load(Ordering::SeqCst) {
            self.set_status("paused", None)?;
            return Err(EngineError::Cancelled); // caller treats as "paused", parts preserved
        }

        // 6. Merge and verify. Part sizes are validated before touching the final file.
        self.set_status("merging", None)?;
        let effective_plan: &[SegmentPlan] = if range_ignored { &plan[..1] } else { &plan };
        let final_path = self.merge_parts(effective_plan, range_ignored)?;
        crate::integrity::verify(&final_path, total, self.sha256_expected.as_deref())?;
        self.cleanup_parts(&plan);

        let db = self.db()?;
        db.conn.execute(
            "UPDATE downloads SET status='completed', downloaded=?1, completed_at=?2, updated_at=?2 WHERE id=?3",
            params![total.map(|t| t as i64).unwrap_or(0), now_ts(), self.id])?;
        db.log_history(Some(&self.id), &self.url, &self.filename, total.map(|t| t as i64), "completed", None)?;
        Ok(final_path)
    }

    fn load_or_plan_segments(&self, total: Option<u64>, n: u32, ranged: bool) -> Result<Vec<SegmentPlan>> {
        let db = self.db()?;
        let mut stmt = db.conn.prepare(
            "SELECT idx, start, end FROM download_segments WHERE download_id=?1 ORDER BY idx")?;
        let existing: Vec<SegmentPlan> = stmt.query_map(params![self.id], |r| {
            Ok(SegmentPlan { idx: r.get(0)?, start: r.get::<_, i64>(1)? as u64, end: r.get::<_, i64>(2)? as u64 })
        })?.collect::<std::result::Result<_, _>>()?;
        drop(stmt);
        if !existing.is_empty() { return Ok(existing); }

        let plan = match (total, ranged) {
            (Some(size), true) => {
                let n = (n as u64).min(size.div_ceil(CHUNK as u64)).max(1);
                let per = size.div_ceil(n);
                (0..n).map(|i| SegmentPlan {
                    idx: i as i64,
                    start: i * per,
                    end: ((i + 1) * per - 1).min(size - 1),
                }).collect()
            }
            (Some(size), false) => vec![SegmentPlan { idx: 0, start: 0, end: size - 1 }],
            (None, _) => vec![SegmentPlan { idx: 0, start: 0, end: u64::MAX }],
        };
        for s in &plan {
            db.conn.execute(
                "INSERT INTO download_segments(download_id, idx, start, end, downloaded, state)
                 VALUES(?1,?2,?3,?4,0,'pending')",
                params![self.id, s.idx, s.start as i64, s.end as i64])?;
        }
        Ok(plan)
    }

    /// Returns true when the server ignored Range requests and the file came down
    /// as one full stream in part 0 (callers merge only that part).
    fn download_segments(&self, plan: &[SegmentPlan], total: Option<u64>) -> Result<bool> {
        let range_ignored = Arc::new(AtomicBool::new(false));
        let counters: Vec<Arc<AtomicU64>> = plan.iter()
            .map(|s| {
                // Resume each segment from its part file on disk (source of truth after a crash).
                let have = std::fs::metadata(part_path(&self.save_dir, &self.filename, s.idx))
                    .map(|m| m.len()).unwrap_or(0);
                Arc::new(AtomicU64::new(have))
            })
            .collect();
        // Sync DB with on-disk part sizes (DB may be ahead if the crash came mid-flush).
        {
            let db = self.db()?;
            for (s, c) in plan.iter().zip(&counters) {
                db.conn.execute(
                    "UPDATE download_segments SET downloaded=?1 WHERE download_id=?2 AND idx=?3",
                    params![c.load(Ordering::SeqCst) as i64, self.id, s.idx])?;
            }
        }

        let last_report = Arc::new(std::sync::Mutex::new(std::time::Instant::now()));
        let first_err: Arc<std::sync::Mutex<Option<EngineError>>> = Arc::new(std::sync::Mutex::new(None));
        let db_path = self.db_path.clone();
        let dl_id = self.id.clone();

        std::thread::scope(|scope| {
            for (s, counter) in plan.iter().zip(&counters) {
                let first_err = Arc::clone(&first_err);
                let counters2 = counters.clone();
                let last_report = Arc::clone(&last_report);
                let range_ignored = Arc::clone(&range_ignored);
                let db_path2 = db_path.clone();
                let dl_id2 = dl_id.clone();
                scope.spawn(move || {
                    let r = self.run_segment(s, counter, &range_ignored);
                    {
                        let mut lr = last_report.lock().unwrap();
                        if lr.elapsed().as_millis() >= 1000 {
                            *lr = std::time::Instant::now();
                            let sum: u64 = counters2.iter().map(|c| c.load(Ordering::SeqCst)).sum();
                            if let Ok(db) = Db::open(&db_path2) {
                                let _ = db.conn.execute(
                                    "UPDATE downloads SET downloaded=?1, updated_at=?2 WHERE id=?3",
                                    params![sum as i64, now_ts(), dl_id2]);
                            }
                            if let Some(cb) = &self.on_progress {
                                cb(Progress {
                                    download_id: dl_id2.clone(),
                                    downloaded: sum,
                                    total,
                                    speed_bps: 0.0,
                                    status: "downloading".into(),
                                });
                            }
                        }
                    }
                    if let Err(e) = r {
                        let mut fe = first_err.lock().unwrap();
                        if fe.is_none() { *fe = Some(e); }
                    }
                });
            }
        });

        // Final checkpoint.
        let sum: u64 = counters.iter().map(|c| c.load(Ordering::SeqCst)).sum();
        let db = self.db()?;
        db.conn.execute("UPDATE downloads SET downloaded=?1, updated_at=?2 WHERE id=?3",
            params![sum as i64, now_ts(), self.id])?;

        let err = first_err.lock().unwrap().take();
        match err {
            Some(EngineError::Cancelled) => Ok(range_ignored.load(Ordering::SeqCst)),
            Some(e) => Err(e),
            None => Ok(range_ignored.load(Ordering::SeqCst)),
        }
    }

    fn run_segment(&self, seg: &SegmentPlan, counter: &AtomicU64, range_ignored: &Arc<AtomicBool>) -> Result<()> {
        // Another thread already discovered the server ignores ranges: segment 0 carries
        // the whole file; every other segment stands down.
        if range_ignored.load(Ordering::SeqCst) && seg.idx != 0 { return Ok(()); }

        let pp = part_path(&self.save_dir, &self.filename, seg.idx);
        let mut have = std::fs::metadata(&pp).map(|m| m.len()).unwrap_or(0);
        if seg.end != u64::MAX {
            let seg_len = seg.end - seg.start + 1;
            if have >= seg_len {
                counter.store(seg_len, Ordering::SeqCst);
                self.mark_segment(seg.idx, seg_len, "done")?;
                return Ok(());
            }
        }

        let agent = http_agent();
        let mut req = agent.get(&self.url);
        for (k, v) in &self.extra_headers {
            req = req.header(k, v);
        }
        if seg.end == u64::MAX {
            if have > 0 { req = req.header("Range", &format!("bytes={}-", seg.start + have)); }
        } else {
            req = req.header("Range", &format!("bytes={}-{}", seg.start + have, seg.end));
        }
        let mut resp = match req.call() {
            Ok(r) => r,
            Err(ureq::Error::StatusCode(code)) => {
                return Err(match code {
                    401 | 403 => EngineError::ExpiredLink(format!("انتهت صلاحية الرابط أثناء التحميل (HTTP {code})")),
                    416 => {
                        if seg.end != u64::MAX { return Ok(()); } // segment already complete
                        EngineError::HttpStatus(code)
                    }
                    _ => EngineError::HttpStatus(code),
                });
            }
            Err(e) => return Err(EngineError::from(e)),
        };

        let status = resp.status().as_u16();
        let sent_range = seg.end != u64::MAX || have > 0;
        match (status, sent_range) {
            (206, true) => {
                // Verify the server honored OUR range, not some other window.
                let cr = resp.headers().get("content-range")
                    .and_then(|v| v.to_str().ok()).map(|s| s.to_string());
                let want_start = seg.start + have;
                let ok = cr.as_deref()
                    .and_then(|v| v.strip_prefix("bytes "))
                    .and_then(|v| v.split('-').next())
                    .and_then(|v| v.parse::<u64>().ok())
                    .map(|start| start == want_start)
                    .unwrap_or(false);
                if !ok {
                    return Err(EngineError::Other(format!(
                        "الخادم أرجع نطاقًا غير المطلوب (Content-Range: {})", cr.unwrap_or_default())));
                }
            }
            (200, true) => {
                // Server ignored our Range request.
                if seg.idx == 0 && seg.start == 0 && have == 0 && !range_ignored.load(Ordering::SeqCst) {
                    // Fall back to one full stream in part 0; other segments stand down.
                    range_ignored.store(true, Ordering::SeqCst);
                } else if seg.idx == 0 && seg.start == 0 && have == 0 && range_ignored.load(Ordering::SeqCst) {
                    // We are the designated full-stream segment.
                } else if have > 0 {
                    // Tried to resume, server restarted: honest refusal unless it plainly
                    // does not support ranges at all.
                    let supports = resp.headers().get("accept-ranges")
                        .and_then(|v| v.to_str().ok())
                        .map(|v| v.eq_ignore_ascii_case("bytes")).unwrap_or(false);
                    if !supports { return Err(EngineError::ResumeUnsupported); }
                    have = 0;
                    counter.store(0, Ordering::SeqCst);
                    std::fs::remove_file(&pp).ok();
                } else {
                    // A nonzero fresh segment got a full body: stand down if segment 0
                    // claimed the full stream; otherwise this is a server contradiction.
                    for _ in 0..40 {
                        if range_ignored.load(Ordering::SeqCst) { return Ok(()); }
                        std::thread::sleep(std::time::Duration::from_millis(50));
                    }
                    if range_ignored.load(Ordering::SeqCst) { return Ok(()); }
                    return Err(EngineError::Other(
                        "الخادم تجاهل طلب التقسيم بشكل غير متسق".into()));
                }
            }
            (200, false) => {} // plain single-stream download, no range sent
            (s, _) => return Err(EngineError::HttpStatus(s)),
        }

        let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&pp)?;
        let mut body = resp.body_mut().as_reader();
        let mut buf = vec![0u8; CHUNK];
        let mut since_flush = 0u64;
        loop {
            if self.cancel.load(Ordering::SeqCst) || self.pause.load(Ordering::SeqCst) {
                break;
            }
            let n = match body.read(&mut buf) {
                Ok(0) => break,
                Ok(n) => n,
                Err(e) => {
                    self.mark_segment(seg.idx, have, "pending")?;
                    return Err(EngineError::Io(e)); // retry manager decides
                }
            };
            self.limiter.acquire(n, &|| self.cancel.load(Ordering::SeqCst) || self.pause.load(Ordering::SeqCst))?;
            file.write_all(&buf[..n])?;
            have += n as u64;
            counter.fetch_add(n as u64, Ordering::SeqCst);
            since_flush += n as u64;
            if since_flush >= 4 * 1024 * 1024 {
                file.flush()?;
                self.mark_segment(seg.idx, have, "active")?;
                since_flush = 0;
            }
        }
        file.flush()?;
        let done = (seg.end != u64::MAX && have >= (seg.end - seg.start + 1))
            || (range_ignored.load(Ordering::SeqCst) && seg.idx == 0);
        self.mark_segment(seg.idx, have, if done { "done" } else { "pending" })?;
        Ok(())
    }

    fn mark_segment(&self, idx: i64, downloaded: u64, state: &str) -> Result<()> {
        let db = self.db()?;
        db.conn.execute(
            "UPDATE download_segments SET downloaded=?1, state=?2 WHERE download_id=?3 AND idx=?4",
            params![downloaded as i64, state, self.id, idx])?;
        Ok(())
    }

    /// Merge parts, validating every part's size BEFORE writing the final file.
    fn merge_parts(&self, plan: &[SegmentPlan], range_ignored: bool) -> Result<PathBuf> {
        for s in plan {
            if range_ignored || s.end == u64::MAX { continue; } // size checked by integrity verify
            let expect = s.end - s.start + 1;
            let actual = std::fs::metadata(part_path(&self.save_dir, &self.filename, s.idx))
                .map(|m| m.len()).unwrap_or(0);
            if actual != expect {
                return Err(EngineError::Integrity {
                    expected: format!("part {} = {} bytes", s.idx, expect),
                    actual: format!("{actual} bytes"),
                });
            }
        }
        let desired = self.save_dir.join(&self.filename);
        let final_path = if self.overwrite { desired } else { unique_path(&desired) };
        let mut out = std::fs::File::create(&final_path)?;
        for s in plan {
            let pp = part_path(&self.save_dir, &self.filename, s.idx);
            let mut f = std::fs::File::open(&pp)
                .map_err(|e| EngineError::Other(format!("missing part {}: {e}", s.idx)))?;
            std::io::copy(&mut f, &mut out)?;
        }
        out.flush()?;
        Ok(final_path)
    }

    fn cleanup_parts(&self, plan: &[SegmentPlan]) {
        for s in plan {
            std::fs::remove_file(part_path(&self.save_dir, &self.filename, s.idx)).ok();
        }
    }
}

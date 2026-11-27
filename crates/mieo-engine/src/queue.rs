//! Queue manager: named queues, per-queue concurrency, priorities, auto-advance,
//! retry with backoff, queue chaining, and finish actions. A failed link never stalls the queue.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use rusqlite::params;

use crate::db::{now_ts, Db};
use crate::download::DownloadTask;
use crate::error::Result;

#[derive(Debug, Clone)]
pub struct QueueInfo {
    pub id: String,
    pub name: String,
    pub concurrency: u32,
    pub sequential: bool,
    pub speed_limit: Option<u64>,
    pub max_retries: u32,
    pub retry_wait_secs: u64,
    pub save_dir: Option<String>,
    pub scheduled_at: Option<i64>,
    pub next_queue_id: Option<String>,
    pub on_finish: String,
    pub state: String,
}

pub fn new_id() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let r: u64 = rand_u64();
    format!("{t:x}-{r:x}")
}

fn rand_u64() -> u64 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    let mut h = RandomState::new().build_hasher();
    h.write_u64(now_ts() as u64);
    h.finish()
}

pub struct QueueManager {
    pub db_path: PathBuf,
}

impl QueueManager {
    pub fn new(db_path: PathBuf) -> Self { QueueManager { db_path } }
    fn db(&self) -> Result<Db> { Db::open(&self.db_path) }

    pub fn create_queue(&self, name: &str) -> Result<String> {
        let id = new_id();
        let db = self.db()?;
        db.conn.execute(
            "INSERT INTO queues(id, name, created_at) VALUES(?1,?2,?3)",
            params![id, name, now_ts()])?;
        Ok(id)
    }

    pub fn get_queue(&self, id: &str) -> Result<QueueInfo> {
        let db = self.db()?;
        let q = db.conn.query_row(
            "SELECT id,name,concurrency,sequential,speed_limit,max_retries,retry_wait_secs,
                    save_dir,scheduled_at,next_queue_id,on_finish,state FROM queues WHERE id=?1",
            params![id],
            |r| Ok(QueueInfo {
                id: r.get(0)?, name: r.get(1)?, concurrency: r.get::<_, i64>(2)? as u32,
                sequential: r.get::<_, i64>(3)? == 1, speed_limit: r.get::<_, Option<i64>>(4)?.map(|v| v as u64),
                max_retries: r.get::<_, i64>(5)? as u32, retry_wait_secs: r.get::<_, i64>(6)? as u64,
                save_dir: r.get(7)?, scheduled_at: r.get(8)?, next_queue_id: r.get(9)?,
                on_finish: r.get(10)?, state: r.get(11)?,
            }))?;
        Ok(q)
    }

    /// Add a download row and place it at the end of a queue (or standalone if queue_id is None).
    #[allow(clippy::too_many_arguments)]
    pub fn add_download(&self, url: &str, save_dir: &str, queue_id: Option<&str>,
                        priority: i64, filename: Option<&str>, segments: u32) -> Result<String> {
        let id = new_id();
        let fname = filename.unwrap_or("").to_string();
        let db = self.db()?;
        // Duplicate guard: same URL already pending/downloading in the same queue.
        if let Some(qid) = queue_id {
            let dup: i64 = db.conn.query_row(
                "SELECT COUNT(*) FROM downloads d JOIN queue_items qi ON qi.download_id=d.id
                 WHERE d.url=?1 AND qi.queue_id=?2 AND d.status IN ('pending','downloading','paused')",
                params![url, qid], |r| r.get(0))?;
            if dup > 0 {
                return Err(crate::error::EngineError::Other(
                    "duplicate: الرابط موجود بالفعل في هذه القائمة".into()));
            }
        }
        db.conn.execute(
            "INSERT INTO downloads(id,url,filename,save_dir,category,queue_id,priority,status,
             segments_count,created_at,updated_at)
             VALUES(?1,?2,?3,?4,NULL,?5,?6,'pending',?7,?8,?8)",
            params![id, url, fname, save_dir, queue_id, priority, segments as i64, now_ts()])?;
        if let Some(qid) = queue_id {
            let pos: i64 = db.conn.query_row(
                "SELECT COALESCE(MAX(position)+1,0) FROM queue_items WHERE queue_id=?1",
                params![qid], |r| r.get(0))?;
            db.conn.execute(
                "INSERT INTO queue_items(queue_id, download_id, position) VALUES(?1,?2,?3)",
                params![qid, id, pos])?;
        }
        db.log_history(Some(&id), url, &fname, None, "added", None)?;
        Ok(id)
    }

    /// Next items to run: pending, ordered by priority then queue position.
    pub fn next_pending(&self, queue_id: &str, limit: u32) -> Result<Vec<String>> {
        let db = self.db()?;
        let mut stmt = db.conn.prepare(
            "SELECT d.id FROM downloads d JOIN queue_items qi ON qi.download_id=d.id
             WHERE qi.queue_id=?1 AND d.status='pending'
             ORDER BY d.priority DESC, qi.position ASC LIMIT ?2")?;
        let rows = stmt.query_map(params![queue_id, limit as i64], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
    }

    pub fn count_active(&self, queue_id: &str) -> Result<u32> {
        let db = self.db()?;
        let n: i64 = db.conn.query_row(
            "SELECT COUNT(*) FROM downloads d JOIN queue_items qi ON qi.download_id=d.id
             WHERE qi.queue_id=?1 AND d.status='downloading'",
            params![queue_id], |r| r.get(0))?;
        Ok(n as u32)
    }

    pub fn set_state(&self, queue_id: &str, state: &str) -> Result<()> {
        let db = self.db()?;
        db.conn.execute("UPDATE queues SET state=?1 WHERE id=?2", params![state, queue_id])?;
        Ok(())
    }

    /// Run one download with the queue's retry policy. Returns Ok(true) if completed,
    /// Ok(false) if failed permanently (queue moves on), Err only on pause/cancel.
    pub fn run_with_retry(&self, queue: &QueueInfo, download_id: &str,
                          pause: &Arc<AtomicBool>, cancel: &Arc<AtomicBool>,
                          limiter: crate::speed::SpeedLimiter) -> Result<bool> {
        let db = self.db()?;
        let (url, filename, save_dir, segments, sha): (String, String, String, i64, Option<String>) =
            db.conn.query_row(
                "SELECT url, filename, save_dir, segments_count, sha256_expected FROM downloads WHERE id=?1",
                params![download_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?;
        let dir = queue.save_dir.clone().unwrap_or(save_dir);
        drop(db);

        for attempt in 1..=queue.max_retries.max(1) {
            if pause.load(Ordering::SeqCst) || cancel.load(Ordering::SeqCst) {
                return Err(crate::error::EngineError::Cancelled);
            }
            let task = DownloadTask {
                db_path: self.db_path.clone(),
                id: download_id.to_string(),
                url: url.clone(),
                filename: filename.clone(),
                save_dir: PathBuf::from(&dir),
                segments_count: segments as u32,
                speed_limit: queue.speed_limit,
                extra_headers: vec![],
                sha256_expected: sha.clone(),
                overwrite: false,
                cancel: Arc::clone(cancel),
                pause: Arc::clone(pause),
                limiter: limiter.clone(),
                on_progress: None,
            };
            match task.run() {
                Ok(_) => return Ok(true),
                Err(crate::error::EngineError::Cancelled) => return Err(crate::error::EngineError::Cancelled),
                Err(e) => {
                    let db = self.db()?;
                    db.conn.execute(
                        "INSERT INTO retry_history(download_id, attempt, error, ts) VALUES(?1,?2,?3,?4)",
                        params![download_id, attempt as i64, e.to_string(), now_ts()])?;
                    let status = if e.to_string().contains("صلاحية") { "needs_refresh" } else { "failed" };
                    db.conn.execute(
                        "UPDATE downloads SET status=?1, error=?2, updated_at=?3 WHERE id=?4",
                        params![status, e.to_string(), now_ts(), download_id])?;
                    db.log_history(Some(download_id), &url, &filename, None, "failed", Some(&e.to_string()))?;
                    if attempt < queue.max_retries {
                        // Backoff between attempts; a failing link never blocks the queue.
                        let wait = queue.retry_wait_secs.min(300);
                        for _ in 0..wait * 10 {
                            if pause.load(Ordering::SeqCst) || cancel.load(Ordering::SeqCst) {
                                return Err(crate::error::EngineError::Cancelled);
                            }
                            std::thread::sleep(std::time::Duration::from_millis(100));
                        }
                    }
                }
            }
        }
        Ok(false)
    }
}

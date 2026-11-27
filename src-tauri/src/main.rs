//! mieo Download — Tauri shell. Thin layer: every command delegates to mieo-engine.
//! Downloads run on engine threads; this file only routes UI intents and emits events.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use mieo_engine::db::{now_ts, seed_default_categories, Db};
use mieo_engine::download::{DownloadTask, Progress};
use mieo_engine::queue::QueueManager;
use mieo_engine::speed::SpeedLimiter;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};

struct DownloadHandle {
    pause: Arc<AtomicBool>,
    cancel: Arc<AtomicBool>,
    limiter: SpeedLimiter,
}

struct AppState {
    db_path: PathBuf,
    download_dir: PathBuf,
    handles: Mutex<HashMap<String, DownloadHandle>>,
    queue_flags: Mutex<HashMap<String, (Arc<AtomicBool>, Arc<AtomicBool>)>>, // queue_id -> (pause, cancel)
    global_limiter: SpeedLimiter,
    fired_schedules: Mutex<std::collections::HashSet<String>>,   // schedule fires once per run
    seen_clipboard: Mutex<std::collections::HashSet<String>>,    // dedupe clipboard URLs
}

fn app_data_dir(app: &AppHandle) -> PathBuf {
    app.path().app_data_dir().unwrap_or_else(|_| PathBuf::from("."))
}

#[derive(Serialize)]
struct DownloadRow {
    id: String, url: String, filename: String, save_dir: String, category: Option<String>,
    queue_id: Option<String>, priority: i64, status: String, error: Option<String>,
    total_size: Option<i64>, downloaded: i64, speed_limit: Option<i64>, created_at: i64,
}

#[derive(Serialize)]
struct QueueRow {
    id: String, name: String, concurrency: i64, speed_limit: Option<i64>,
    max_retries: i64, retry_wait_secs: i64, save_dir: Option<String>,
    scheduled_at: Option<i64>, next_queue_id: Option<String>, on_finish: String, state: String,
}

#[derive(Serialize)]
struct Dashboard {
    total: i64, active: i64, completed: i64, failed: i64, queued: i64, paused: i64,
    downloads: Vec<DownloadRow>, queues: Vec<QueueRow>,
}

fn db(state: &AppState) -> Result<Db, String> { Db::open(&state.db_path).map_err(|e| e.to_string()) }

fn query_downloads(d: &Db, filter: Option<&str>) -> Result<Vec<DownloadRow>, String> {
    let sql = match filter {
        Some(f) => format!("SELECT id,url,filename,save_dir,category,queue_id,priority,status,error,total_size,downloaded,speed_limit,created_at FROM downloads WHERE status='{f}' ORDER BY created_at DESC LIMIT 500"),
        None => "SELECT id,url,filename,save_dir,category,queue_id,priority,status,error,total_size,downloaded,speed_limit,created_at FROM downloads ORDER BY created_at DESC LIMIT 500".to_string(),
    };
    let mut stmt = d.conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |r| Ok(DownloadRow {
        id: r.get(0)?, url: r.get(1)?, filename: r.get(2)?, save_dir: r.get(3)?,
        category: r.get(4)?, queue_id: r.get(5)?, priority: r.get(6)?, status: r.get(7)?,
        error: r.get(8)?, total_size: r.get(9)?, downloaded: r.get(10)?, speed_limit: r.get(11)?,
        created_at: r.get(12)?,
    })).map_err(|e| e.to_string())?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

#[tauri::command]
fn get_dashboard(state: tauri::State<AppState>) -> Result<Dashboard, String> {
    let d = db(&state)?;
    let count = |s: &str| -> i64 {
        d.conn.query_row("SELECT COUNT(*) FROM downloads WHERE status=?1", rusqlite::params![s], |r| r.get(0)).unwrap_or(0)
    };
    let total: i64 = d.conn.query_row("SELECT COUNT(*) FROM downloads", [], |r| r.get(0)).unwrap_or(0);
    let mut qs = d.conn.prepare(
        "SELECT id,name,concurrency,speed_limit,max_retries,retry_wait_secs,save_dir,scheduled_at,next_queue_id,on_finish,state FROM queues ORDER BY created_at")
        .map_err(|e| e.to_string())?;
    let queues = qs.query_map([], |r| Ok(QueueRow {
        id: r.get(0)?, name: r.get(1)?, concurrency: r.get(2)?, speed_limit: r.get(3)?,
        max_retries: r.get(4)?, retry_wait_secs: r.get(5)?, save_dir: r.get(6)?,
        scheduled_at: r.get(7)?, next_queue_id: r.get(8)?, on_finish: r.get(9)?, state: r.get(10)?,
    })).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(Dashboard {
        total,
        active: count("downloading"),
        completed: count("completed"),
        failed: count("failed"),
        queued: count("pending"),
        paused: count("paused"),
        downloads: query_downloads(&d, None)?,
        queues,
    })
}

#[derive(Deserialize)]
struct AddOptions {
    dir: Option<String>, queue_id: Option<String>, priority: Option<i64>,
    segments: Option<u32>, start_now: Option<bool>, filename: Option<String>,
    referer: Option<String>, cookies: Option<String>,
}

fn spawn_hls_download(app: AppHandle, state_db: PathBuf, id: String) {
    let pause = Arc::new(AtomicBool::new(false));
    let cancel = Arc::new(AtomicBool::new(false));
    let limiter = SpeedLimiter::unlimited();
    app.state::<AppState>().handles.lock().unwrap().insert(id.clone(), DownloadHandle {
        pause: Arc::clone(&pause), cancel: Arc::clone(&cancel), limiter: limiter.clone(),
    });
    std::thread::spawn(move || {
        let meta = Db::open(&state_db).ok().and_then(|d| d.conn.query_row(
            "SELECT url, filename, save_dir, headers_json FROM downloads WHERE id=?1",
            rusqlite::params![id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?,
                    r.get::<_, Option<String>>(3)?))).ok());
        if let Some((url, filename, dir, hj)) = meta {
            let hdrs: Vec<(String, String)> = hj.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
            let save = PathBuf::from(dir);
            let _ = Db::open(&state_db).map(|d| d.conn.execute(
                "UPDATE downloads SET status='downloading', updated_at=?1 WHERE id=?2",
                rusqlite::params![now_ts(), id]));
            let task = mieo_engine::hls::HlsTask {
                db_path: &state_db, id: &id, url: &url, save_dir: &save,
                filename, extra_headers: &hdrs, limiter, pause, cancel,
            };
            match mieo_engine::hls::download_hls(&task) {
                Ok(p) => { let _ = app.emit("download-state-changed", format!("{id} done {}", p.display())); }
                Err(e) => {
                    if let Ok(d) = Db::open(&state_db) {
                        let st = if e.to_string().contains("Cancelled") { "paused" } else { "failed" };
                        let _ = d.conn.execute("UPDATE downloads SET status=?1, error=?2, updated_at=?3 WHERE id=?4",
                            rusqlite::params![st, e.to_string(), now_ts(), id]);
                    }
                }
            }
        }
        app.state::<AppState>().handles.lock().unwrap().remove(&id);
        let _ = app.emit("download-state-changed", id);
    });
}

fn spawn_download(app: AppHandle, state_db: PathBuf, id: String) {
    let handles = app.state::<AppState>().handles.lock().unwrap();
    if handles.contains_key(&id) { return; }
    drop(handles);
    let pause = Arc::new(AtomicBool::new(false));
    let cancel = Arc::new(AtomicBool::new(false));
    let limiter = SpeedLimiter::unlimited();
    app.state::<AppState>().handles.lock().unwrap().insert(id.clone(), DownloadHandle {
        pause: Arc::clone(&pause), cancel: Arc::clone(&cancel), limiter: limiter.clone(),
    });
    std::thread::spawn(move || {
        let meta = Db::open(&state_db).and_then(|d| {
            d.conn.query_row(
                "SELECT url, filename, save_dir, segments_count, speed_limit, sha256_expected FROM downloads WHERE id=?1",
                rusqlite::params![id], |r| Ok((
                    r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?, r.get::<_, Option<i64>>(4)?, r.get::<_, Option<String>>(5)?)))
                .map_err(|e| mieo_engine::EngineError::Db(e))
        });
        let (url, filename, dir, segments, limit, sha) = match meta {
            Ok(m) => m,
            Err(e) => { let _ = app.emit("download-error", format!("{id}: {e}")); return; }
        };
        let hdrs: Vec<(String, String)> = Db::open(&state_db).ok()
            .and_then(|d| d.conn.query_row("SELECT headers_json FROM downloads WHERE id=?1",
                rusqlite::params![id], |r| r.get::<_, Option<String>>(0)).ok().flatten())
            .and_then(|j| serde_json::from_str(&j).ok())
            .unwrap_or_default();
        let global_rate = app.state::<AppState>().global_limiter.current_rate();
        let effective = match (limit.map(|v| v as u64), global_rate) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
        if let Some(l) = effective { limiter.set_rate(Some(l)); }
        let app2 = app.clone();
        let id2 = id.clone();
        let last = Arc::new(Mutex::new(std::time::Instant::now()));
        let last_bytes = Arc::new(Mutex::new(0u64));
        let task = DownloadTask {
            db_path: state_db.clone(), id: id.clone(), url, filename, save_dir: PathBuf::from(dir),
            segments_count: segments as u32, speed_limit: limit.map(|v| v as u64),
            extra_headers: hdrs, sha256_expected: sha, overwrite: false,
            cancel, pause, limiter,
            on_progress: Some(Box::new(move |p: Progress| {
                let mut lb = last_bytes.lock().unwrap();
                let mut li = last.lock().unwrap();
                let secs = li.elapsed().as_secs_f64();
                let speed = if secs > 0.0 { (p.downloaded - *lb) as f64 / secs } else { 0.0 };
                *lb = p.downloaded; *li = std::time::Instant::now();
                let _ = app2.emit("download-progress", serde_json::json!({
                    "id": id2, "downloaded": p.downloaded, "total": p.total, "speed_bps": speed,
                }));
            })),
        };
        let _ = task.run();
        app.state::<AppState>().handles.lock().unwrap().remove(&id);
        let _ = app.emit("download-state-changed", id);
    });
}

#[tauri::command]
fn add_download(app: AppHandle, state: tauri::State<AppState>, url: String, opts: AddOptions) -> Result<String, String> {
    if !(url.starts_with("http://") || url.starts_with("https://") || url.starts_with("ftp://")) {
        return Err("الرابط غير صالح".into());
    }
    let dir = opts.dir.clone().unwrap_or_else(|| state.download_dir.to_string_lossy().to_string());
    let qm = QueueManager::new(state.db_path.clone());
    let id = qm.add_download(&url, &dir, opts.queue_id.as_deref(),
        opts.priority.unwrap_or(0), opts.filename.as_deref(), opts.segments.unwrap_or(8))
        .map_err(|e| e.to_string())?;
    // Persist extra headers (Referer / Cookie) for protected links.
    let mut hdrs: Vec<(String, String)> = vec![];
    if let Some(r) = &opts.referer { if !r.is_empty() { hdrs.push(("Referer".into(), r.clone())); } }
    if let Some(c) = &opts.cookies { if !c.is_empty() { hdrs.push(("Cookie".into(), c.clone())); } }
    if !hdrs.is_empty() {
        if let Ok(d) = Db::open(&state.db_path) {
            let _ = d.conn.execute("UPDATE downloads SET headers_json=?1 WHERE id=?2",
                rusqlite::params![serde_json::to_string(&hdrs).unwrap_or_default(), id]);
        }
    }
    if opts.start_now.unwrap_or(true) && opts.queue_id.is_none() {
        let is_hls = url.split('?').next().map(|u| u.to_lowercase().ends_with(".m3u8")).unwrap_or(false);
        if is_hls {
            spawn_hls_download(app, state.db_path.clone(), id.clone());
        } else {
            spawn_download(app, state.db_path.clone(), id.clone());
        }
    }
    Ok(id)
}

#[tauri::command]
fn add_batch(state: tauri::State<AppState>, urls: Vec<String>, queue_id: Option<String>, dir: Option<String>) -> Result<serde_json::Value, String> {
    let qm = QueueManager::new(state.db_path.clone());
    let d = dir.unwrap_or_else(|| state.download_dir.to_string_lossy().to_string());
    let mut added = 0; let mut skipped = 0; let mut invalid = 0;
    for u in urls {
        let u = u.trim().to_string();
        if !(u.starts_with("http://") || u.starts_with("https://")) { invalid += 1; continue; }
        match qm.add_download(&u, &d, queue_id.as_deref(), 0, None, 8) {
            Ok(_) => added += 1,
            Err(e) if e.to_string().contains("duplicate") => skipped += 1,
            Err(_) => invalid += 1,
        }
    }
    Ok(serde_json::json!({"added": added, "skipped_duplicates": skipped, "invalid": invalid}))
}

#[tauri::command]
fn pause_download(state: tauri::State<AppState>, id: String) -> Result<(), String> {
    if let Some(h) = state.handles.lock().unwrap().get(&id) { h.pause.store(true, Ordering::SeqCst); }
    Ok(())
}

#[tauri::command]
fn resume_download(app: AppHandle, state: tauri::State<AppState>, id: String) -> Result<(), String> {
    if state.handles.lock().unwrap().contains_key(&id) { return Ok(()); } // already running
    let is_hls = Db::open(&state.db_path).ok()
        .and_then(|d| d.conn.query_row("SELECT url FROM downloads WHERE id=?1",
            rusqlite::params![&id], |r| r.get::<_, String>(0)).ok())
        .map(|u| u.split('?').next().map(|x| x.to_lowercase().ends_with(".m3u8")).unwrap_or(false))
        .unwrap_or(false);
    if is_hls { spawn_hls_download(app, state.db_path.clone(), id); }
    else { spawn_download(app, state.db_path.clone(), id); }
    Ok(())
}

/// Refresh an expired link: keep saved parts, swap the URL, mark pending.
#[tauri::command]
fn update_url(state: tauri::State<AppState>, id: String, new_url: String) -> Result<(), String> {
    if !(new_url.starts_with("http://") || new_url.starts_with("https://")) {
        return Err("الرابط غير صالح".into());
    }
    let d = db(&state)?;
    d.conn.execute(
        "UPDATE downloads SET url=?1, status='pending', error=NULL, updated_at=?2 WHERE id=?3",
        rusqlite::params![new_url, now_ts(), id]).map_err(|e| e.to_string())?;
    d.log_history(Some(&id), &new_url, "", None, "added", Some("url refreshed")).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn cancel_download(state: tauri::State<AppState>, id: String) -> Result<(), String> {
    if let Some(h) = state.handles.lock().unwrap().get(&id) { h.cancel.store(true, Ordering::SeqCst); }
    let d = db(&state)?;
    d.conn.execute("UPDATE downloads SET status='cancelled', updated_at=?1 WHERE id=?2",
        rusqlite::params![now_ts(), id]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn remove_download(state: tauri::State<AppState>, id: String, delete_file: bool) -> Result<(), String> {
    if let Some(h) = state.handles.lock().unwrap().get(&id) { h.cancel.store(true, Ordering::SeqCst); }
    let d = db(&state)?;
    let path: Option<(String, String, String)> = d.conn.query_row(
        "SELECT save_dir, filename, status FROM downloads WHERE id=?1", rusqlite::params![id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).ok();
    if delete_file {
        if let Some((dir, f, _)) = &path {
            let p = PathBuf::from(dir).join(f);
            if p.exists() { std::fs::remove_file(p).ok(); }
        }
    }
    // Remove part files too.
    if let Some((dir, f, _)) = &path {
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.starts_with(&format!("{f}.mieo-part-")) { std::fs::remove_file(e.path()).ok(); }
        }
    }
    d.conn.execute("DELETE FROM download_segments WHERE download_id=?1", rusqlite::params![id]).map_err(|e| e.to_string())?;
    d.conn.execute("DELETE FROM queue_items WHERE download_id=?1", rusqlite::params![id]).map_err(|e| e.to_string())?;
    d.conn.execute("DELETE FROM downloads WHERE id=?1", rusqlite::params![id]).map_err(|e| e.to_string())?;
    d.log_history(Some(&id), "", &path.map(|(_, f, _)| f).unwrap_or_default(), None, "deleted", None).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn set_speed_limit(state: tauri::State<AppState>, id: String, limit: Option<i64>) -> Result<(), String> {
    if let Some(h) = state.handles.lock().unwrap().get(&id) {
        h.limiter.set_rate(limit.map(|v| v as u64));
    }
    let d = db(&state)?;
    d.conn.execute("UPDATE downloads SET speed_limit=?1, updated_at=?2 WHERE id=?3",
        rusqlite::params![limit, now_ts(), id]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn create_queue(state: tauri::State<AppState>, name: String) -> Result<String, String> {
    QueueManager::new(state.db_path.clone()).create_queue(&name).map_err(|e| e.to_string())
}

#[tauri::command]
fn update_queue(state: tauri::State<AppState>, id: String, concurrency: Option<i64>,
                speed_limit: Option<i64>, max_retries: Option<i64>, retry_wait_secs: Option<i64>,
                save_dir: Option<String>, scheduled_at: Option<i64>, next_queue_id: Option<String>,
                on_finish: Option<String>) -> Result<(), String> {
    let d = db(&state)?;
    if let Some(v) = concurrency { d.conn.execute("UPDATE queues SET concurrency=?1 WHERE id=?2", rusqlite::params![v, id]).map_err(|e| e.to_string())?; }
    d.conn.execute("UPDATE queues SET speed_limit=?1 WHERE id=?2", rusqlite::params![speed_limit, id]).map_err(|e| e.to_string())?;
    if let Some(v) = max_retries { d.conn.execute("UPDATE queues SET max_retries=?1 WHERE id=?2", rusqlite::params![v, id]).map_err(|e| e.to_string())?; }
    if let Some(v) = retry_wait_secs { d.conn.execute("UPDATE queues SET retry_wait_secs=?1 WHERE id=?2", rusqlite::params![v, id]).map_err(|e| e.to_string())?; }
    if let Some(v) = save_dir { d.conn.execute("UPDATE queues SET save_dir=?1 WHERE id=?2", rusqlite::params![v, id]).map_err(|e| e.to_string())?; }
    d.conn.execute("UPDATE queues SET scheduled_at=?1 WHERE id=?2", rusqlite::params![scheduled_at, id]).map_err(|e| e.to_string())?;
    d.conn.execute("UPDATE queues SET next_queue_id=?1 WHERE id=?2", rusqlite::params![next_queue_id, id]).map_err(|e| e.to_string())?;
    if let Some(v) = on_finish { d.conn.execute("UPDATE queues SET on_finish=?1 WHERE id=?2", rusqlite::params![v, id]).map_err(|e| e.to_string())?; }
    Ok(())
}

/// Run a queue with REAL parallel workers: up to `concurrency` downloads at once,
/// auto-advance, retry policy per item, chain to the next queue, then the finish action.
fn run_queue_worker(app: AppHandle, db_path: PathBuf, qid: String) {
    let qm = QueueManager::new(db_path.clone());
    let q = match qm.get_queue(&qid) { Ok(q) => q, Err(_) => return };
    let flags = app.state::<AppState>().queue_flags.lock().unwrap()
        .get(&qid).cloned()
        .unwrap_or_else(|| {
            let f = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
            app.state::<AppState>().queue_flags.lock().unwrap().insert(qid.clone(), f.clone());
            f
        });
    let (pause, cancel) = flags;
    let limiter = q.speed_limit.map(|v| SpeedLimiter::new(v as u64)).unwrap_or_else(SpeedLimiter::unlimited);
    let active = Arc::new(std::sync::atomic::AtomicU32::new(0));

    loop {
        if cancel.load(Ordering::SeqCst) { let _ = qm.set_state(&qid, "stopped"); return; }
        if pause.load(Ordering::SeqCst) { let _ = qm.set_state(&qid, "paused"); return; }
        let in_flight = active.load(Ordering::SeqCst);
        let slots = q.concurrency.max(1).saturating_sub(in_flight);
        if slots == 0 { std::thread::sleep(std::time::Duration::from_millis(300)); continue; }
        let next = match qm.next_pending(&qid, slots) { Ok(n) => n, Err(_) => break };
        if next.is_empty() {
            if in_flight > 0 { std::thread::sleep(std::time::Duration::from_millis(500)); continue; }
            // Queue finished.
            let _ = qm.set_state(&qid, "done");
            let _ = app.emit("queue-finished", qid.clone());
            match q.on_finish.as_str() {
                "exit_app" => { app.exit(0); }
                "shutdown_pc" => {
                    // Always ask first: the UI confirms, then issues confirm_shutdown.
                    let _ = app.emit("confirm-shutdown", qid.clone());
                }
                _ => {}
            }
            // Chain: actually start the next queue's worker.
            if let Some(next_q) = &q.next_queue_id {
                let _ = qm.set_state(next_q, "running");
                let (p2, c2) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
                app.state::<AppState>().queue_flags.lock().unwrap().insert(next_q.clone(), (p2, c2));
                let app2 = app.clone();
                let db2 = db_path.clone();
                let nq = next_q.clone();
                std::thread::spawn(move || run_queue_worker(app2, db2, nq));
            }
            return;
        }
        for dl in next {
            let a = Arc::clone(&active);
            let p = Arc::clone(&pause);
            let c = Arc::clone(&cancel);
            let lim = limiter.clone();
            let db2 = db_path.clone();
            let q2 = q.clone();
            std::thread::spawn(move || {
                a.fetch_add(1, Ordering::SeqCst);
                let qm2 = QueueManager::new(db2);
                let _ = qm2.run_with_retry(&q2, &dl, &p, &c, lim);
                a.fetch_sub(1, Ordering::SeqCst);
            });
        }
    }
}

#[tauri::command]
fn start_queue(app: AppHandle, state: tauri::State<AppState>, id: String) -> Result<(), String> {
    let qm = QueueManager::new(state.db_path.clone());
    qm.set_state(&id, "running").map_err(|e| e.to_string())?;
    let pause = Arc::new(AtomicBool::new(false));
    let cancel = Arc::new(AtomicBool::new(false));
    state.queue_flags.lock().unwrap().insert(id.clone(), (pause, cancel));
    let db_path = state.db_path.clone();
    std::thread::spawn(move || run_queue_worker(app, db_path, id));
    Ok(())
}

/// User confirmed the post-queue PC shutdown (Windows only; 60s grace, abortable with shutdown /a).
#[tauri::command]
fn confirm_shutdown() -> Result<(), String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("shutdown").args(["/s", "/t", "60"]).spawn()
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn pause_queue(state: tauri::State<AppState>, id: String) -> Result<(), String> {
    if let Some((p, _)) = state.queue_flags.lock().unwrap().get(&id) { p.store(true, Ordering::SeqCst); }
    Ok(())
}

#[tauri::command]
fn stop_queue(state: tauri::State<AppState>, id: String) -> Result<(), String> {
    if let Some((p, c)) = state.queue_flags.lock().unwrap().get(&id) {
        p.store(true, Ordering::SeqCst); c.store(true, Ordering::SeqCst);
    }
    QueueManager::new(state.db_path.clone()).set_state(&id, "stopped").map_err(|e| e.to_string())
}

#[tauri::command]
fn get_settings(state: tauri::State<AppState>) -> Result<serde_json::Value, String> {
    let d = db(&state)?;
    let mut stmt = d.conn.prepare("SELECT key, value FROM app_settings").map_err(|e| e.to_string())?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).map_err(|e| e.to_string())?;
    let mut map = serde_json::Map::new();
    for r in rows.flatten() { map.insert(r.0, serde_json::Value::String(r.1)); }
    Ok(serde_json::Value::Object(map))
}

#[tauri::command]
fn save_settings(state: tauri::State<AppState>, settings: serde_json::Map<String, serde_json::Value>) -> Result<(), String> {
    let d = db(&state)?;
    for (k, v) in settings {
        let val = v.as_str().map(|s| s.to_string()).unwrap_or_else(|| v.to_string());
        d.set_setting(&k, &val).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn get_categories(state: tauri::State<AppState>) -> Result<serde_json::Value, String> {
    let d = db(&state)?;
    let mut stmt = d.conn.prepare("SELECT name, extensions, folder FROM categories").map_err(|e| e.to_string())?;
    let rows: Vec<_> = stmt.query_map([], |r| Ok((
        r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)))
        .map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(serde_json::json!(rows.iter().map(|(n, e, f)| serde_json::json!({
        "name": n, "extensions": e, "folder": f
    })).collect::<Vec<_>>()))
}

#[tauri::command]
fn save_category(state: tauri::State<AppState>, name: String, extensions: String, folder: String) -> Result<(), String> {
    let d = db(&state)?;
    d.conn.execute("INSERT OR REPLACE INTO categories(name, extensions, folder) VALUES(?1,?2,?3)",
        rusqlite::params![name, extensions, folder]).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn get_history(state: tauri::State<AppState>, limit: Option<i64>) -> Result<serde_json::Value, String> {
    let d = db(&state)?;
    let mut stmt = d.conn.prepare(
        "SELECT datetime(ts,'unixepoch','localtime'), event, filename, url, detail FROM download_history ORDER BY ts DESC LIMIT ?1")
        .map_err(|e| e.to_string())?;
    let rows: Vec<_> = stmt.query_map(rusqlite::params![limit.unwrap_or(200)], |r| Ok((
        r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?,
        r.get::<_, String>(3)?, r.get::<_, Option<String>>(4)?)))
        .map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(serde_json::json!(rows))
}

#[tauri::command]
fn get_stats(state: tauri::State<AppState>) -> Result<serde_json::Value, String> {
    let d = db(&state)?;
    let total_files: i64 = d.conn.query_row("SELECT COUNT(*) FROM downloads WHERE status='completed'", [], |r| r.get(0)).unwrap_or(0);
    let total_bytes: i64 = d.conn.query_row("SELECT COALESCE(SUM(total_size),0) FROM downloads WHERE status='completed'", [], |r| r.get(0)).unwrap_or(0);
    let failed: i64 = d.conn.query_row("SELECT COUNT(*) FROM downloads WHERE status='failed'", [], |r| r.get(0)).unwrap_or(0);
    Ok(serde_json::json!({
        "completed_files": total_files, "completed_bytes": total_bytes, "failed": failed,
    }))
}

#[tauri::command]
fn backup_state(state: tauri::State<AppState>, dest: String) -> Result<(), String> {
    let src = &state.db_path;
    std::fs::copy(src, &dest).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
fn open_path(path: String) -> Result<(), String> {
    tauri_plugin_opener::open_path(path, None::<&str>).map_err(|e| e.to_string())
}

fn recover_on_startup(app: &AppHandle) {
    let state = app.state::<AppState>();
    if let Ok(d) = Db::open(&state.db_path) {
        let _ = d.recoverable_downloads();
        let _ = seed_default_categories(&d);
        // Defaults on first run.
        if d.get_setting("language").ok().flatten().is_none() {
            let _ = d.set_setting("language", "ar");
            let _ = d.set_setting("theme", "dark");
            let _ = d.set_setting("clipboard_watch", "true");
            let _ = d.set_setting("max_concurrent", "3");
            let _ = d.set_setting("segments", "8");
        }
    }
}

/// Background scheduler + browser-capture poller + starter + clipboard watch.
/// No open ports; the DB is the bridge between the app and the browser host.
fn background_loop(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(2));
        let state = app.state::<AppState>();
        let settings_val = |key: &str| -> Option<String> {
            Db::open(&state.db_path).ok().and_then(|d| d.get_setting(key).ok().flatten())
        };
        if let Ok(d) = Db::open(&state.db_path) {
            // 1. Browser-captured links waiting for user approval.
            if let Ok(mut stmt) = d.conn.prepare(
                "SELECT id, url, filename FROM downloads WHERE status='browser_pending' LIMIT 20") {
                let rows: Vec<(String, String, String)> = stmt.query_map([], |r| {
                    Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
                }).map(|m| m.filter_map(|r| r.ok()).collect()).unwrap_or_default();
                for (id, url, filename) in rows {
                    let _ = app.emit("browser-capture", serde_json::json!({
                        "id": id, "url": url, "filename": filename,
                    }));
                }
            }
            // 2. Due schedules: start the queue worker FOR REAL, once per schedule per run.
            if let Ok(due) = mieo_engine::scheduler::due_schedules(&d) {
                for sch in due {
                    let already = state.fired_schedules.lock().unwrap().contains(&sch.id);
                    if already { continue; }
                    state.fired_schedules.lock().unwrap().insert(sch.id.clone());
                    if let Some(qid) = sch.queue_id {
                        let _ = QueueManager::new(state.db_path.clone()).set_state(&qid, "running");
                        let app2 = app.clone();
                        let db2 = state.db_path.clone();
                        std::thread::spawn(move || run_queue_worker(app2, db2, qid));
                    } else if let Some(dl) = sch.download_id {
                        spawn_download(app.clone(), state.db_path.clone(), dl);
                    }
                }
            }
            // 3. Global max-concurrent starter for standalone pending downloads.
            let maxc: usize = settings_val("max_concurrent")
                .and_then(|v| v.parse().ok()).unwrap_or(3);
            let running = state.handles.lock().unwrap().len();
            if running < maxc {
                if let Ok(mut stmt) = d.conn.prepare(
                    "SELECT id, url FROM downloads WHERE status='pending' AND queue_id IS NULL
                     ORDER BY priority DESC, created_at ASC LIMIT ?1") {
                    let ids: Vec<(String, String)> = stmt.query_map(
                        rusqlite::params![(maxc - running) as i64],
                        |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
                        .map(|m| m.filter_map(|r| r.ok()).collect()).unwrap_or_default();
                    for (id, url) in ids {
                        let hls = url.split('?').next().map(|u| u.to_lowercase().ends_with(".m3u8")).unwrap_or(false);
                        if hls { spawn_hls_download(app.clone(), state.db_path.clone(), id); }
                        else { spawn_download(app.clone(), state.db_path.clone(), id); }
                    }
                }
            }
            // 4. Global speed limit from settings (applies to new downloads; the lower of
            //    per-download and global wins).
            if let Some(kb) = settings_val("global_speed_limit").and_then(|v| v.parse::<u64>().ok()) {
                if kb > 0 { state.global_limiter.set_rate(Some(kb * 1024)); }
            }
        }
        // 5. Clipboard watch: surface copied download links for APPROVAL, never auto-start.
        if settings_val("clipboard_watch").as_deref() == Some("true") {
            {
                use tauri_plugin_clipboard_manager::ClipboardExt;
                if let Ok(txt) = app.clipboard().read_text() {
                    let u = txt.trim();
                    if (u.starts_with("http://") || u.starts_with("https://")) && u.len() < 2048 {
                        let mut seen = state.seen_clipboard.lock().unwrap();
                        if !seen.contains(u) {
                            seen.insert(u.to_string());
                            let _ = app.emit("clipboard-url", u.to_string());
                        }
                    }
                }
            }
        }
    });
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .setup(|app| {
            let dir = app_data_dir(&app.handle());
            std::fs::create_dir_all(&dir).ok();
            let downloads = dir.join("downloads");
            std::fs::create_dir_all(&downloads).ok();
            let state = AppState {
                db_path: dir.join("mieo.db"),
                download_dir: downloads,
                handles: Mutex::new(HashMap::new()),
                queue_flags: Mutex::new(HashMap::new()),
                global_limiter: SpeedLimiter::unlimited(),
                fired_schedules: Mutex::new(std::collections::HashSet::new()),
                seen_clipboard: Mutex::new(std::collections::HashSet::new()),
            };
            app.manage(state);
            recover_on_startup(&app.handle());
            background_loop(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_dashboard, add_download, add_batch, pause_download, resume_download,
            cancel_download, remove_download, set_speed_limit, create_queue, update_queue,
            start_queue, pause_queue, stop_queue, get_settings, save_settings,
            get_categories, save_category, get_history, get_stats, backup_state, open_path,
            update_url, confirm_shutdown,
        ])
        .run(tauri::generate_context!())
        .expect("error while running mieo Download");
}

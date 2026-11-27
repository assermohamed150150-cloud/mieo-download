//! mieo-cli: foreground runner for the mieo Download engine.
//! The Tauri app embeds the same engine; this CLI exists for testing and portable-core use.

use anyhow::Result;
use mieo_engine::db::{seed_default_categories, Db};
use mieo_engine::download::{DownloadTask, Progress};
use mieo_engine::queue::QueueManager;
use mieo_engine::speed::SpeedLimiter;
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

fn data_dir() -> PathBuf {
    let base = std::env::var("MIEO_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("USERPROFILE").or_else(|_| std::env::var("HOME")).unwrap_or_else(|_| ".".into());
            PathBuf::from(home).join(".mieo-download")
        });
    std::fs::create_dir_all(&base).ok();
    base
}

fn db_path() -> PathBuf { data_dir().join("mieo.db") }

fn default_download_dir() -> PathBuf {
    let d = data_dir().join("downloads");
    std::fs::create_dir_all(&d).ok();
    d
}

fn human(n: u64) -> String {
    const U: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut v = n as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 { v /= 1024.0; i += 1; }
    format!("{v:.1} {}", U[i])
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    // Browsers launch the native host with the extension origin as the only argument,
    // e.g. "chrome-extension://<id>/" — detect that and enter host mode automatically.
    let cmd_owned;
    let cmd = match args.get(1).map(|s| s.as_str()) {
        Some(a) if a.starts_with("chrome-extension://") || a.starts_with("extension://")
            || a.starts_with("microsoft-edge-extension://") => "native-host",
        Some(a) => a,
        None => { cmd_owned = "help".to_string(); &cmd_owned }
    };
    let db = Db::open(&db_path())?;
    seed_default_categories(&db)?;

    match cmd {
        // mieo-cli download <url> [dir] [segments]
        "download" => {
            let url = args.get(2).ok_or_else(|| anyhow::anyhow!("usage: mieo-cli download <url> [dir] [segments]"))?;
            let dir = args.get(3).map(PathBuf::from).unwrap_or_else(default_download_dir);
            let segments: u32 = args.get(4).and_then(|s| s.parse().ok()).unwrap_or(8);
            let id = mieo_engine::queue::new_id();
            db.conn.execute(
                "INSERT INTO downloads(id,url,filename,save_dir,status,segments_count,created_at,updated_at)
                 VALUES(?1,?2,'',?3,'pending',?4,1,1)",
                rusqlite::params![id, url, dir.to_string_lossy().to_string(), segments])?;
            let t0 = std::time::Instant::now();
            let task = DownloadTask {
                db_path: db_path(), id: id.clone(), url: url.clone(), filename: String::new(),
                save_dir: dir, segments_count: segments, speed_limit: None,
                extra_headers: vec![], sha256_expected: None, overwrite: false,
                cancel: Arc::new(AtomicBool::new(false)), pause: Arc::new(AtomicBool::new(false)),
                limiter: SpeedLimiter::unlimited(),
                on_progress: Some(Box::new(move |p: Progress| {
                    let pct = p.total.map(|t| p.downloaded as f64 / t as f64 * 100.0);
                    match pct {
                        Some(pc) => eprint!("\r{} / {} ({pc:.1}%)", human(p.downloaded), p.total.map(human).unwrap_or_default()),
                        None => eprint!("\r{}", human(p.downloaded)),
                    }
                })),
            };
            match task.run() {
                Ok(path) => {
                    eprintln!();
                    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                    println!("تم التحميل: {} ({} في {:.1}s)", path.display(), human(size), t0.elapsed().as_secs_f64());
                }
                Err(e) => { eprintln!(); println!("فشل التحميل: {e}"); std::process::exit(1); }
            }
        }
        // mieo-cli queue-create <name> | queue-add <name> <url> | queue-run <name>
        "queue-create" => {
            let name = args.get(2).ok_or_else(|| anyhow::anyhow!("usage: queue-create <name>"))?;
            let qm = QueueManager::new(db_path());
            println!("queue {} = {}", name, qm.create_queue(name)?);
        }
        "queue-add" => {
            let (name, url) = (args.get(2).cloned(), args.get(3).cloned());
            let (name, url) = match (name, url) { (Some(n), Some(u)) => (n, u),
                _ => anyhow::bail!("usage: queue-add <queue_id> <url>") };
            let qm = QueueManager::new(db_path());
            let id = qm.add_download(&url, &default_download_dir().to_string_lossy(), Some(&name), 0, None, 8)?;
            println!("added {id}");
        }
        "queue-run" => {
            let qid = args.get(2).cloned().ok_or_else(|| anyhow::anyhow!("usage: queue-run <queue_id>"))?;
            let qm = QueueManager::new(db_path());
            let q = qm.get_queue(&qid)?;
            qm.set_state(&qid, "running")?;
            let pause = Arc::new(AtomicBool::new(false));
            let cancel = Arc::new(AtomicBool::new(false));
            let limiter = q.speed_limit.map(SpeedLimiter::new).unwrap_or_else(SpeedLimiter::unlimited);
            let mut ok = 0; let mut failed = 0;
            loop {
                let slots = q.concurrency.max(1) as i64 - qm.count_active(&qid)? as i64;
                if slots <= 0 { std::thread::sleep(std::time::Duration::from_millis(300)); continue; }
                let next = qm.next_pending(&qid, slots as u32)?;
                if next.is_empty() { break; }
                for id in next {
                    match qm.run_with_retry(&q, &id, &pause, &cancel, limiter.clone()) {
                        Ok(true) => { ok += 1; println!("[ok] {id}"); }
                        Ok(false) => { failed += 1; println!("[failed] {id} (القائمة مستمرة)"); }
                        Err(_) => { qm.set_state(&qid, "paused")?; break; }
                    }
                }
            }
            qm.set_state(&qid, "done")?;
            println!("انتهت القائمة: {ok} ناجح، {failed} فاشل");
        }

        // mieo-cli native-host : Chrome/Edge Native Messaging endpoint.
        // Protocol: 4-byte little-endian length + JSON, on stdin/stdout. No network ports.
        "native-host" => {
            use std::io::{Read, Write};
            let stdin = std::io::stdin();
            let stdout = std::io::stdout();
            loop {
                let mut len_buf = [0u8; 4];
                let mut lock = stdin.lock();
                if lock.read_exact(&mut len_buf).is_err() { break; } // browser closed
                let len = u32::from_le_bytes(len_buf) as usize;
                if len == 0 || len > 1024 * 1024 { break; }
                let mut msg = vec![0u8; len];
                if lock.read_exact(&mut msg).is_err() { break; }
                drop(lock);
                let v: serde_json::Value = serde_json::from_slice(&msg)
                    .unwrap_or(serde_json::json!({}));
                let url = v.get("url").and_then(|u| u.as_str()).unwrap_or("").to_string();
                let filename = v.get("filename").and_then(|f| f.as_str()).unwrap_or("").to_string();
                let referrer = v.get("referrer").and_then(|r| r.as_str()).unwrap_or("").to_string();
                let resp = if url.starts_with("http://") || url.starts_with("https://") {
                    let id = mieo_engine::queue::new_id();
                    let dir = default_download_dir().to_string_lossy().to_string();
                    let hdrs: Vec<(String, String)> = if referrer.is_empty() { vec![] }
                        else { vec![("Referer".to_string(), referrer.clone())] };
                    let r = db.conn.execute(
                        "INSERT INTO downloads(id,url,filename,save_dir,status,segments_count,headers_json,created_at,updated_at)
                         VALUES(?1,?2,?3,?4,'browser_pending',8,?5,1,1)",
                        rusqlite::params![id, url, filename, dir,
                            serde_json::to_string(&hdrs).unwrap_or_default()]);
                    match r {
                        Ok(_) => { let _ = db.log_history(Some(&id), &url, &filename, None, "added", Some("from browser extension")); serde_json::json!({"ok": true, "id": id}) }
                        Err(e) => serde_json::json!({"ok": false, "error": e.to_string()}),
                    }
                } else {
                    serde_json::json!({"ok": false, "error": "invalid url"})
                };
                let out = serde_json::to_vec(&resp)?;
                let mut w = stdout.lock();
                w.write_all(&(out.len() as u32).to_le_bytes())?;
                w.write_all(&out)?;
                w.flush()?;
            }
        }
        "list" => {
            let mut stmt = db.conn.prepare(
                "SELECT id, filename, status, downloaded, total_size FROM downloads ORDER BY created_at DESC LIMIT 50")?;
            let rows = stmt.query_map([], |r| Ok((
                r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?, r.get::<_, Option<i64>>(4)?)))?;
            for r in rows {
                let (id, f, s, d, t) = r?;
                println!("{id}  {s:12} {}/{}  {}", human(d as u64), t.map(|v| human(v as u64)).unwrap_or("?".into()), f);
            }
        }
        "history" => {
            let mut stmt = db.conn.prepare(
                "SELECT datetime(ts,'unixepoch'), event, filename, url FROM download_history ORDER BY ts DESC LIMIT 30")?;
            let rows = stmt.query_map([], |r| Ok((
                r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)))?;
            for r in rows { let (ts, e, f, u) = r?; println!("{ts}  {e:10} {f}  {u}"); }
        }
        _ => {
            println!("mieo Download CLI — أوامر:");
            println!("  download <url> [dir] [segments]   تحميل ملف");
            println!("  queue-create <name>               إنشاء قائمة");
            println!("  queue-add <queue_id> <url>        إضافة رابط لقائمة");
            println!("  queue-run <queue_id>              تشغيل قائمة بالتتابع");
            println!("  native-host                          نقطة اتصال إضافة المتصفح");
            println!("  list | history                    عرض التحميلات والسجل");
        }
    }
    Ok(())
}

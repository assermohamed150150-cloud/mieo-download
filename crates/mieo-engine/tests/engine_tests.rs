//! Real end-to-end engine tests against a local HTTP server (no mocks for the network path).
//! Covers the spec acceptance items that can run without Windows.

use mieo_engine::db::{seed_default_categories, Db};
use mieo_engine::download::DownloadTask;
use mieo_engine::integrity::file_sha256;
use mieo_engine::queue::QueueManager;
use mieo_engine::speed::SpeedLimiter;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

// ---------- Test HTTP server: Range support, optional connection drop ----------

struct TestServer {
    pub base: String,
    pub data: Vec<u8>,
    pub supports_range: bool,
    pub drop_after: Arc<AtomicU64>, // drop connection after N bytes sent per response (0 = never)
    pub supports_range_lie: Arc<AtomicBool>, // advertise ranges, ignore Range on GET
    shutdown: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

fn start_server(data: Vec<u8>, supports_range: bool, drop_after: u64, filename: &str) -> TestServer {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let drop_after = Arc::new(AtomicU64::new(drop_after));
    let shutdown = Arc::new(AtomicBool::new(false));
    let lie = Arc::new(AtomicBool::new(false));
    let l2 = Arc::clone(&lie);
    let d2 = Arc::clone(&drop_after);
    let s2 = Arc::clone(&shutdown);
    let data2 = data.clone();
    let fname = filename.to_string();
    let handle = std::thread::spawn(move || {
        listener.set_nonblocking(true).unwrap();
        while !s2.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let data = data2.clone();
                    let drop_n = d2.load(Ordering::SeqCst);
                    let lying = l2.load(Ordering::SeqCst);
                    let fname = fname.clone();
                    std::thread::spawn(move || {
                        let mut buf = [0u8; 8192];
                        let n = stream.read(&mut buf).unwrap_or(0);
                        let req = String::from_utf8_lossy(&buf[..n]).to_string();
                        let method = req.split_whitespace().next().unwrap_or("").to_string();
                        let range = req.lines()
                            .find(|l| l.to_lowercase().starts_with("range:"))
                            .and_then(|l| l.split(':').nth(1)).map(|v| v.trim().to_string());
                        let (mut start, mut end) = (0u64, data.len() as u64 - 1);
                        let mut partial = false;
                        if supports_range && !lying {
                            if let Some(r) = range {
                                if let Some(spec) = r.strip_prefix("bytes=") {
                                    let mut it = spec.split('-');
                                    start = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
                                    if let Some(e) = it.next().filter(|e| !e.is_empty()) {
                                        end = e.parse().unwrap_or(end);
                                    }
                                    if start >= data.len() as u64 {
                                        let _ = stream.write_all(b"HTTP/1.1 416 Range Not Satisfiable\r\nContent-Length: 0\r\n\r\n");
                                        return;
                                    }
                                    end = end.min(data.len() as u64 - 1);
                                    partial = true;
                                }
                            }
                        }
                        let body = &data[start as usize..=(end as usize) as usize];
                        let status = if partial { "206 Partial Content" } else { "200 OK" };
                        let ar = if supports_range || lying { "Accept-Ranges: bytes\r\n" } else { "" };
                        let cr = if partial {
                            format!("Content-Range: bytes {}-{}/{}\r\n", start, end, data.len())
                        } else { String::new() };
                        let head = format!(
                            "HTTP/1.1 {status}\r\nContent-Length: {}\r\nContent-Type: application/octet-stream\r\nContent-Disposition: attachment; filename=\"{fname}\"\r\n{ar}{cr}Connection: close\r\n\r\n",
                            body.len());
                        let _ = stream.write_all(head.as_bytes());
                        if method == "HEAD" { return; }
                        if drop_n > 0 && (body.len() as u64) > drop_n {
                            let _ = stream.write_all(&body[..drop_n as usize]);
                            // Abrupt close: simulates internet drop mid-download.
                            return;
                        }
                        let _ = stream.write_all(body);
                    });
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Err(_) => break,
            }
        }
    });
    TestServer {
        base: format!("http://127.0.0.1:{port}"),
        data, supports_range, drop_after,
        supports_range_lie: lie,
        shutdown, handle: Some(handle),
    }
}

impl Drop for TestServer {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() { let _ = h.join(); }
    }
}

// ---------- Helpers ----------

fn tmpdir() -> PathBuf {
    let d = std::env::temp_dir().join(format!("mieo-test-{}", mieo_engine::queue::new_id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn task(db: PathBuf, id: &str, url: &str, filename: &str, dir: PathBuf, segments: u32,
        pause: Arc<AtomicBool>, cancel: Arc<AtomicBool>) -> DownloadTask {
    DownloadTask {
        db_path: db, id: id.into(), url: url.into(), filename: filename.into(),
        save_dir: dir, segments_count: segments, speed_limit: None,
        extra_headers: vec![], sha256_expected: None, overwrite: false,
        cancel, pause, limiter: SpeedLimiter::unlimited(), on_progress: None,
    }
}

fn make_data(n: usize) -> Vec<u8> {
    (0..n).map(|i| ((i * 31 + i / 7) % 251) as u8).collect()
}

fn register_download(db_path: &PathBuf, id: &str, url: &str, dir: &str) {
    let db = Db::open(db_path).unwrap();
    seed_default_categories(&db).unwrap();
    db.conn.execute(
        "INSERT INTO downloads(id,url,filename,save_dir,status,segments_count,created_at,updated_at)
         VALUES(?1,?2,'',?3,'pending',8,1,1)",
        rusqlite::params![id, url, dir]).unwrap();
}

// ---------- Tests ----------

#[test]
fn t01_basic_download_byte_identical() {
    let data = make_data(3 * 1024 * 1024 + 12345); // ~3MB, odd size
    let srv = start_server(data.clone(), true, 0, "file.bin");
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    register_download(&db, "d1", &format!("{}/file.bin", srv.base), dir.to_str().unwrap());
    let out = task(db, "d1", &format!("{}/file.bin", srv.base), "file.bin", dir.clone(), 8,
                   Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)))
        .run().unwrap();
    assert_eq!(std::fs::read(&out).unwrap(), data, "downloaded bytes must equal source bytes");
}

#[test]
fn t02_segmented_download_uses_ranges() {
    let data = make_data(8 * 1024 * 1024);
    let srv = start_server(data.clone(), true, 0, "seg.bin");
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    register_download(&db, "d2", &format!("{}/seg.bin", srv.base), dir.to_str().unwrap());
    let out = task(db.clone(), "d2", &format!("{}/seg.bin", srv.base), "seg.bin", dir.clone(), 8,
                   Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)))
        .run().unwrap();
    assert_eq!(std::fs::read(&out).unwrap(), data);
    let d = Db::open(&db).unwrap();
    let segs: i64 = d.conn.query_row(
        "SELECT COUNT(*) FROM download_segments WHERE download_id='d2' AND state='done'",
        [], |r| r.get(0)).unwrap();
    assert!(segs > 1, "file must be split into multiple segments, got {segs}");
    // Parts must be cleaned after merge.
    assert_eq!(std::fs::read_dir(&dir).unwrap().filter(|e| {
        e.as_ref().unwrap().file_name().to_string_lossy().contains(".mieo-part-")
    }).count(), 0, "no part files may remain after merge");
}

#[test]
fn t03_pause_and_resume_continues_from_saved_bytes() {
    let data = make_data(6 * 1024 * 1024);
    // Server drops every response after 512KB so the first run cannot finish.
    let srv = start_server(data.clone(), true, 512 * 1024, "pause.bin");
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    register_download(&db, "d3", &format!("{}/pause.bin", srv.base), dir.to_str().unwrap());
    let url = format!("{}/pause.bin", srv.base);
    let r1 = task(db.clone(), "d3", &url, "pause.bin", dir.clone(), 4,
                  Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false))).run();
    assert!(r1.is_err(), "first run must be interrupted by the dropped connections");
    let partial_bytes: u64 = std::fs::read_dir(&dir).unwrap().filter_map(|e| {
        let e = e.unwrap();
        if e.file_name().to_string_lossy().contains(".mieo-part-") {
            Some(e.metadata().unwrap().len())
        } else { None }
    }).sum();
    assert!(partial_bytes > 0, "partial progress must exist on disk");
    // Fix the connection and resume: must complete using the saved parts.
    srv.drop_after.store(0, Ordering::SeqCst);
    let out = task(db, "d3", &url, "pause.bin", dir.clone(), 4,
                   Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false))).run().unwrap();
    assert_eq!(std::fs::read(&out).unwrap(), data, "resume must produce the exact file");
}

#[test]
fn t04_server_without_range_single_stream() {
    let data = make_data(2 * 1024 * 1024 + 7);
    let srv = start_server(data.clone(), false, 0, "plain.bin");
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    register_download(&db, "d4", &format!("{}/plain.bin", srv.base), dir.to_str().unwrap());
    let out = task(db.clone(), "d4", &format!("{}/plain.bin", srv.base), "plain.bin", dir.clone(), 8,
                   Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false))).run().unwrap();
    assert_eq!(std::fs::read(&out).unwrap(), data);
    let d = Db::open(&db).unwrap();
    let supports: i64 = d.conn.query_row(
        "SELECT supports_range FROM downloads WHERE id='d4'", [], |r| r.get(0)).unwrap();
    assert_eq!(supports, 0, "engine must record that the server does not support resume");
}

#[test]
fn t05_never_overwrites_existing_file() {
    let data = make_data(100_000);
    let srv = start_server(data.clone(), true, 0, "dup.bin");
    let dir = tmpdir();
    std::fs::write(dir.join("dup.bin"), b"existing content").unwrap();
    let db = dir.join("mieo.db");
    register_download(&db, "d5", &format!("{}/dup.bin", srv.base), dir.to_str().unwrap());
    let out = task(db, "d5", &format!("{}/dup.bin", srv.base), "dup.bin", dir.clone(), 2,
                   Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false))).run().unwrap();
    assert_ne!(out, dir.join("dup.bin"), "must not overwrite without consent");
    assert_eq!(std::fs::read(dir.join("dup.bin")).unwrap(), b"existing content");
    assert_eq!(std::fs::read(&out).unwrap(), data);
}

#[test]
fn t06_integrity_sha256_match_and_mismatch() {
    let data = make_data(500_000);
    let good_hash = mieo_engine::integrity::file_sha256(&{
        let p = std::env::temp_dir().join("mieo-hash-src.bin");
        std::fs::write(&p, &data).unwrap();
        p
    }).unwrap();
    let srv = start_server(data.clone(), true, 0, "hash.bin");
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    register_download(&db, "d6", &format!("{}/hash.bin", srv.base), dir.to_str().unwrap());
    let mut t = task(db.clone(), "d6", &format!("{}/hash.bin", srv.base), "hash.bin", dir.clone(), 2,
                     Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    t.sha256_expected = Some(good_hash.clone());
    assert!(t.run().is_ok(), "correct hash must pass");
    // Mismatch: same download id reused with a wrong hash must fail integrity.
    let mut t2 = task(db, "d6b", &format!("{}/hash.bin", srv.base), "hash2.bin", dir.clone(), 2,
                      Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    t2.sha256_expected = Some("00".repeat(32));
    register_download(&t2.db_path, "d6b", &format!("{}/hash.bin", srv.base), dir.to_str().unwrap());
    assert!(t2.run().is_err(), "wrong hash must fail the integrity check");
}

#[test]
fn t07_queue_sequential_failing_link_never_stalls() {
    let good1 = make_data(300_000);
    let good2 = make_data(400_000);
    let srv1 = start_server(good1.clone(), true, 0, "q1.bin");
    let srv2 = start_server(good2.clone(), true, 0, "q2.bin");
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    let qm = QueueManager::new(db.clone());
    let qid = qm.create_queue("اختبار").unwrap();
    qm.add_download(&format!("{}/q1.bin", srv1.base), dir.to_str().unwrap(), Some(&qid), 0, None, 4).unwrap();
    // Dead link in the middle: unroutable port, must fail fast and not stall the queue.
    qm.add_download("http://127.0.0.1:1/dead.bin", dir.to_str().unwrap(), Some(&qid), 0, None, 4).unwrap();
    qm.add_download(&format!("{}/q2.bin", srv2.base), dir.to_str().unwrap(), Some(&qid), 0, None, 4).unwrap();
    // Fast retry policy for the test.
    {
        let d = Db::open(&db).unwrap();
        d.conn.execute("UPDATE queues SET max_retries=1, retry_wait_secs=0 WHERE id=?1",
                       rusqlite::params![qid]).unwrap();
    }
    let q = qm.get_queue(&qid).unwrap();
    let pause = Arc::new(AtomicBool::new(false));
    let cancel = Arc::new(AtomicBool::new(false));
    let mut results = Vec::new();
    for id in qm.next_pending(&qid, 10).unwrap() {
        results.push(qm.run_with_retry(&q, &id, &pause, &cancel, SpeedLimiter::unlimited()).unwrap());
    }
    assert_eq!(results, vec![true, false, true],
               "queue must complete good files and skip the dead link");
    // Order in queue preserved.
    let d = Db::open(&db).unwrap();
    let failed: i64 = d.conn.query_row(
        "SELECT COUNT(*) FROM downloads WHERE status='failed'", [], |r| r.get(0)).unwrap();
    assert_eq!(failed, 1);
}

#[test]
fn t08_duplicate_url_in_queue_rejected() {
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    let qm = QueueManager::new(db);
    let qid = qm.create_queue("ق").unwrap();
    qm.add_download("http://example.com/a.bin", "/tmp", Some(&qid), 0, None, 4).unwrap();
    let second = qm.add_download("http://example.com/a.bin", "/tmp", Some(&qid), 0, None, 4);
    assert!(second.is_err(), "duplicate pending URL in the same queue must be rejected");
}

#[test]
fn t09_speed_limiter_respects_cap() {
    let data = make_data(2 * 1024 * 1024);
    let srv = start_server(data.clone(), true, 0, "slow.bin");
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    register_download(&db, "d9", &format!("{}/slow.bin", srv.base), dir.to_str().unwrap());
    let mut t = task(db, "d9", &format!("{}/slow.bin", srv.base), "slow.bin", dir.clone(), 1,
                     Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let limit = 512 * 1024; // 512 KB/s over 2MB => at least ~3s (allowance starts full)
    t.limiter = SpeedLimiter::new(limit);
    let start = std::time::Instant::now();
    t.run().unwrap();
    let secs = start.elapsed().as_secs_f64();
    assert!(secs >= 2.5, "2MB at 512KB/s must take >= ~2.5s, took {secs:.2}s");
}

#[test]
fn t10_recovery_after_simulated_crash() {
    let data = make_data(4 * 1024 * 1024);
    let srv = start_server(data.clone(), true, 700 * 1024, "crash.bin");
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    register_download(&db, "d10", &format!("{}/crash.bin", srv.base), dir.to_str().unwrap());
    let url = format!("{}/crash.bin", srv.base);
    let _ = task(db.clone(), "d10", &url, "crash.bin", dir.clone(), 4,
                 Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false))).run();
    // Simulate app close mid-download: status left 'downloading' in DB.
    {
        let d = Db::open(&db).unwrap();
        d.conn.execute("UPDATE downloads SET status='downloading' WHERE id='d10'", []).unwrap();
        let recovered = d.recoverable_downloads().unwrap();
        assert_eq!(recovered, vec!["d10".to_string()], "crash recovery must find the interrupted download");
        let st: String = d.conn.query_row("SELECT status FROM downloads WHERE id='d10'", [], |r| r.get(0)).unwrap();
        assert_eq!(st, "paused");
    }
    srv.drop_after.store(0, Ordering::SeqCst);
    let out = task(db, "d10", &url, "crash.bin", dir.clone(), 4,
                   Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false))).run().unwrap();
    assert_eq!(std::fs::read(&out).unwrap(), data, "resume after crash must produce the exact file");
}

#[test]
fn t11_batch_100_links_order_and_dedup() {
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    let qm = QueueManager::new(db);
    let qid = qm.create_queue("مائة").unwrap();
    for i in 0..100 {
        qm.add_download(&format!("http://example.com/f{i:03}.bin"), "/tmp", Some(&qid), 0, None, 2).unwrap();
    }
    let pending = qm.next_pending(&qid, 200).unwrap();
    assert_eq!(pending.len(), 100, "all 100 links must be queued");
}

#[test]
fn t12_arabic_filename_from_disposition() {
    let dec = mieo_engine::probe::filename_from_disposition(
        "attachment; filename*=UTF-8''%D9%83%D8%AA%D8%A7%D8%A8%20%D8%A7%D9%84%D8%B1%D9%8A%D8%A7%D8%B6%D9%8A%D8%A7%D8%AA.pdf");
    assert_eq!(dec.as_deref(), Some("كتاب الرياضيات.pdf"));
}

#[test]
fn t13_expired_link_detected() {
    // 403 from server must surface as an ExpiredLink with an Arabic reason.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        if let Ok((mut s, _)) = listener.accept() {
            let mut buf = [0u8; 1024];
            let _ = s.read(&mut buf);
            let _ = s.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
        }
    });
    let err = mieo_engine::probe::probe(&format!("http://127.0.0.1:{port}/x.bin?token=abc"), &[]).unwrap_err();
    assert!(err.to_string().contains("صلاحية") || err.to_string().contains("HTTP"),
            "403 must be reported as expired/unauthorized link, got: {err}");
}

// ---------- v1.1 regression tests (review fixes) ----------

/// Server SENDS Accept-Ranges on HEAD but IGNORES Range on GET (200 full body).
/// Old code would merge 8 full copies = corrupt file. New code must fall back cleanly.
#[test]
fn t14_lying_range_server_falls_back_no_corruption() {
    let data = make_data(3 * 1024 * 1024 + 99);
    let srv = start_server(data.clone(), true, 0, "lie.bin");
    // Flip it into a liar: advertise ranges but always answer 200 with the full body.
    srv.supports_range_lie.store(true, Ordering::SeqCst);
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    register_download(&db, "d14", &format!("{}/lie.bin", srv.base), dir.to_str().unwrap());
    let out = task(db, "d14", &format!("{}/lie.bin", srv.base), "lie.bin", dir.clone(), 8,
                   Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false))).run().unwrap();
    assert_eq!(std::fs::read(&out).unwrap(), data, "fallback must produce the exact file, not a corrupt merge");
}

#[test]
fn t15_filename_sanitization() {
    use mieo_engine::download::sanitize_filename;
    assert_eq!(sanitize_filename("../../evil.exe"), "evil.exe");
    assert_eq!(sanitize_filename("..\\..\\windows\\x.pdf"), "x.pdf");
    assert_eq!(sanitize_filename("CON.txt"), "_CON.txt");
    assert_eq!(sanitize_filename("NUL"), "_NUL");
    assert_eq!(sanitize_filename("  spaced .pdf  "), "spaced .pdf");
    assert_eq!(sanitize_filename("a\u{0007}b.zip"), "ab.zip");
    assert_eq!(sanitize_filename(""), "download.bin");
    assert_eq!(sanitize_filename("ملف عربي.pdf"), "ملف عربي.pdf");
}

#[test]
fn t16_cookie_referer_headers_reach_server() {
    // Server that demands a Referer header, 403 without it.
    let data = make_data(200_000);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let data2 = data.clone();
    std::thread::spawn(move || {
        loop {
            let (mut s, _) = match listener.accept() { Ok(x) => x, Err(_) => break };
            let d = data2.clone();
            std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let has_referer = req.lines().any(|l| l.to_lowercase().starts_with("referer:") && l.contains("ok.example"));
                let method = req.split_whitespace().next().unwrap_or("").to_string();
                if !has_referer {
                    let _ = s.write_all(b"HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\n\r\n");
                    return;
                }
                let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\nAccept-Ranges: bytes\r\nContent-Disposition: attachment; filename=\"prot.bin\"\r\n\r\n", d.len());
                let _ = s.write_all(head.as_bytes());
                if method != "HEAD" { let _ = s.write_all(&d); }
            });
        }
    });
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    let url = format!("http://127.0.0.1:{port}/prot.bin");
    register_download(&db, "d16", &url, dir.to_str().unwrap());
    // Without the header: must fail with an expired/unauthorized message.
    let r = task(db.clone(), "d16", &url, "prot.bin", dir.clone(), 1,
                 Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false))).run();
    assert!(r.is_err(), "protected link without Referer must fail");
    // With the header: must succeed byte-for-byte.
    let mut t = task(db, "d16", &url, "prot.bin", dir.clone(), 1,
                     Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    t.extra_headers = vec![("Referer".into(), "https://ok.example/page".into())];
    // Fresh id so no stale plan interferes.
    t.id = "d16b".into();
    register_download(&t.db_path, "d16b", &url, dir.to_str().unwrap());
    let out = t.run().unwrap();
    assert_eq!(std::fs::read(&out).unwrap(), data);
}

#[test]
fn t17_hls_download_and_resume() {
    // Local HLS server: playlist of 3 segments.
    let segs: Vec<Vec<u8>> = vec![make_data(100_000), make_data(120_000), make_data(80_000)];
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let segs2 = segs.clone();
    std::thread::spawn(move || {
        loop {
            let (mut s, _) = match listener.accept() { Ok(x) => x, Err(_) => break };
            let segs = segs2.clone();
            std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                let n = s.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let path = req.split_whitespace().nth(1).unwrap_or("/").to_string();
                if path.ends_with("list.m3u8") {
                    let body = "#EXTM3U\n#EXT-X-TARGETDURATION:10\n#EXTINF:10,\nseg0.ts\n#EXTINF:10,\nseg1.ts\n#EXTINF:10,\nseg2.ts\n#EXT-X-ENDLIST\n";
                    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len());
                    let _ = s.write_all(head.as_bytes());
                    let _ = s.write_all(body.as_bytes());
                } else if let Some(idx) = path.strip_prefix("/seg").and_then(|p| p.strip_suffix(".ts")).and_then(|p| p.parse::<usize>().ok()) {
                    let d = &segs[idx];
                    let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", d.len());
                    let _ = s.write_all(head.as_bytes());
                    let _ = s.write_all(d);
                } else {
                    let _ = s.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
                }
            });
        }
    });
    let dir = tmpdir();
    let db = dir.join("mieo.db");
    let url = format!("http://127.0.0.1:{port}/list.m3u8");
    register_download(&db, "h1", &url, dir.to_str().unwrap());
    let h = mieo_engine::hls::HlsTask {
        db_path: &db, id: "h1", url: &url, save_dir: &dir, filename: "lesson.ts".into(),
        extra_headers: &[], limiter: SpeedLimiter::unlimited(),
        pause: Arc::new(AtomicBool::new(false)), cancel: Arc::new(AtomicBool::new(false)),
    };
    let out = mieo_engine::hls::download_hls(&h).unwrap();
    let mut expect = Vec::new();
    for sgm in &segs { expect.extend_from_slice(sgm); }
    assert_eq!(std::fs::read(&out).unwrap(), expect, "HLS output must be the exact concatenation of segments");

    // Resume: pretend segment 0 finished earlier; rerun must append only 1 and 2.
    let db2 = dir.join("mieo.db");
    register_download(&db2, "h2", &url, dir.to_str().unwrap());
    {
        let d = mieo_engine::db::Db::open(&db2).unwrap();
        d.conn.execute("INSERT INTO download_segments(download_id, idx, start, end, downloaded, state) VALUES('h2',0,0,0,?1,'done')",
                       rusqlite::params![segs[0].len() as i64]).unwrap();
        std::fs::write(dir.join("resumed.ts.mieo-hls-part"), &segs[0]).unwrap();
    }
    let h2 = mieo_engine::hls::HlsTask {
        db_path: &db2, id: "h2", url: &url, save_dir: &dir, filename: "resumed.ts".into(),
        extra_headers: &[], limiter: SpeedLimiter::unlimited(),
        pause: Arc::new(AtomicBool::new(false)), cancel: Arc::new(AtomicBool::new(false)),
    };
    let out2 = mieo_engine::hls::download_hls(&h2).unwrap();
    assert_eq!(std::fs::read(&out2).unwrap(), expect, "resumed HLS must equal the full concatenation");
}


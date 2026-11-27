-- mieo Download schema v1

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

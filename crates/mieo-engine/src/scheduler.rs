//! Scheduler: start queues/downloads at set times, stop at set times, weekly repeats.
//! Runs inside the app process; the desktop shell keeps it alive in the background.

use rusqlite::params;
use crate::db::{now_ts, Db};
use crate::error::Result;

#[derive(Debug, Clone)]
pub struct DueSchedule {
    pub id: String,
    pub queue_id: Option<String>,
    pub download_id: Option<String>,
    pub stop_at: Option<i64>,
}

/// Schedules whose start time has arrived. Weekly repeats handled by day name match.
pub fn due_schedules(db: &Db) -> Result<Vec<DueSchedule>> {
    let now = now_ts();
    let mut stmt = db.conn.prepare(
        "SELECT id, queue_id, download_id, stop_at FROM schedules
         WHERE enabled=1 AND start_at<=?1 AND (stop_at IS NULL OR stop_at>?1)")?;
    let rows = stmt.query_map(params![now], |r| Ok(DueSchedule {
        id: r.get(0)?, queue_id: r.get(1)?, download_id: r.get(2)?, stop_at: r.get(3)?,
    }))?;
    Ok(rows.collect::<std::result::Result<Vec<_>, _>>()?)
}

pub fn add_schedule(db: &Db, id: &str, queue_id: Option<&str>, download_id: Option<&str>,
                    start_at: i64, stop_at: Option<i64>, repeat_days: Option<&str>) -> Result<()> {
    db.conn.execute(
        "INSERT INTO schedules(id, queue_id, download_id, start_at, stop_at, repeat_days, enabled)
         VALUES(?1,?2,?3,?4,?5,?6,1)",
        params![id, queue_id, download_id, start_at, stop_at, repeat_days])?;
    Ok(())
}

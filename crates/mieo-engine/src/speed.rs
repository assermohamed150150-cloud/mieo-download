//! Token-bucket speed limiter, shareable across segment threads.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct SpeedLimiter {
    inner: Arc<Mutex<Inner>>,
}

struct Inner {
    rate: Option<u64>, // bytes per second; None = unlimited
    allowance: f64,
    last: Instant,
}

impl SpeedLimiter {
    pub fn unlimited() -> Self {
        SpeedLimiter { inner: Arc::new(Mutex::new(Inner { rate: None, allowance: 0.0, last: Instant::now() })) }
    }
    pub fn new(rate_bps: u64) -> Self {
        SpeedLimiter { inner: Arc::new(Mutex::new(Inner { rate: Some(rate_bps), allowance: rate_bps as f64, last: Instant::now() })) }
    }
    pub fn set_rate(&self, rate: Option<u64>) {
        let mut g = self.inner.lock().unwrap();
        g.rate = rate;
        g.allowance = rate.unwrap_or(0) as f64;
        g.last = Instant::now();
    }
    pub fn current_rate(&self) -> Option<u64> {
        self.inner.lock().unwrap().rate
    }
    /// Block until `n` bytes are allowed, respecting pause/cancel via `should_stop`.
    pub fn acquire(&self, n: usize, should_stop: &dyn Fn() -> bool) -> crate::error::Result<()> {
        loop {
            if should_stop() { return Err(crate::error::EngineError::Cancelled); }
            {
                let mut g = self.inner.lock().unwrap();
                if g.rate.is_none() { return Ok(()); }
                let rate = g.rate.unwrap() as f64;
                let now = Instant::now();
                let elapsed = now.duration_since(g.last).as_secs_f64();
                g.last = now;
                g.allowance = (g.allowance + elapsed * rate).min(rate);
                if g.allowance >= n as f64 {
                    g.allowance -= n as f64;
                    return Ok(());
                }
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

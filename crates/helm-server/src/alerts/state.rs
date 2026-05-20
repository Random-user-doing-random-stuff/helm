//! Sliding window of recent samples for a (rule, device) pair.

use std::collections::VecDeque;

#[derive(Debug)]
pub struct SampleWindow {
    window_ms: i64,
    samples: VecDeque<(i64, f64)>, // (ts_unix_ms, value)
}

impl SampleWindow {
    pub fn new(window_seconds: i32) -> Self {
        Self {
            window_ms: (window_seconds.max(1) as i64) * 1000,
            samples: VecDeque::with_capacity(64),
        }
    }

    pub fn push(&mut self, value: f64, ts_unix_ms: i64) {
        self.samples.push_back((ts_unix_ms, value));
        let cutoff = ts_unix_ms - self.window_ms;
        while let Some(&(t, _)) = self.samples.front() {
            if t < cutoff {
                self.samples.pop_front();
            } else {
                break;
            }
        }
    }

    /// Returns true if every sample in the window satisfies the predicate
    /// AND there's at least one sample. Empty windows are inconclusive.
    pub fn all_satisfy(&self, pred: impl Fn(f64) -> bool) -> bool {
        if self.samples.is_empty() {
            return false;
        }
        self.samples.iter().all(|(_, v)| pred(*v))
    }
}

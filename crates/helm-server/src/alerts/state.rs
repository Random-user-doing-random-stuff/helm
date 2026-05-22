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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_window_is_inconclusive() {
        let w = SampleWindow::new(60);
        // Predicate that's always true must still return false on an empty window.
        assert!(!w.all_satisfy(|_| true));
    }

    #[test]
    fn fires_when_every_sample_satisfies() {
        let mut w = SampleWindow::new(60);
        w.push(95.0, 1000);
        w.push(96.0, 2000);
        w.push(97.0, 3000);
        assert!(w.all_satisfy(|v| v > 90.0));
    }

    #[test]
    fn does_not_fire_with_a_single_dip() {
        let mut w = SampleWindow::new(60);
        w.push(95.0, 1000);
        w.push(50.0, 2000); // dip
        w.push(96.0, 3000);
        assert!(!w.all_satisfy(|v| v > 90.0));
    }

    #[test]
    fn evicts_samples_older_than_window() {
        let mut w = SampleWindow::new(10); // 10 seconds = 10_000 ms
        w.push(50.0, 0);
        w.push(95.0, 5_000);
        w.push(96.0, 11_000); // <- pushes the 50.0 out (cutoff = 11_000 - 10_000 = 1_000)
                              // Now only samples with ts >= 1000 remain: 5000, 11000.
        assert!(w.all_satisfy(|v| v > 90.0));
    }

    #[test]
    fn window_with_one_sample_evaluates() {
        let mut w = SampleWindow::new(60);
        w.push(99.0, 1000);
        assert!(w.all_satisfy(|v| v >= 99.0));
        assert!(!w.all_satisfy(|v| v < 99.0));
    }
}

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

    // ── Mutation-testing closers ────────────────────────────────────────────
    //
    // cargo-mutants flagged that the eviction logic in `push` would pass tests
    // with `-` → `/` (different cutoff arithmetic) and `<` → `<=` (off-by-one
    // boundary). These tests target exactly those cases.

    #[test]
    fn cutoff_uses_subtraction_not_division() {
        // With window_seconds=10 (window_ms=10_000) and ts=20_000, the
        // intended cutoff is 20_000 - 10_000 = 10_000.
        // If someone replaced subtraction with division, cutoff would be
        // 20_000 / 10_000 = 2; a sample at ts=5 would be evicted (because
        // 5 < 2 is false → it stays), but a sample at ts=1 (which should
        // stay under the *real* cutoff of 10_000) would also stay, so we
        // need to be more careful. Use a window where the two arithmetics
        // diverge in a sample-visible way:
        let mut w = SampleWindow::new(10);
        w.push(50.0, 8_000); // under real cutoff (10_000), should be evicted
        w.push(99.0, 20_000);
        // With subtraction (correct): cutoff = 10_000, the 8_000 sample is
        //   pruned (since 8_000 < 10_000), only 99.0 remains, all_satisfy(>=90) = true.
        // With division (mutated):    cutoff = 2, the 8_000 sample stays
        //   (since 8_000 < 2 is false), and all_satisfy(>=90) sees the
        //   50.0 and returns false.
        assert!(w.all_satisfy(|v| v >= 90.0));
    }

    #[test]
    fn sample_exactly_at_cutoff_is_retained() {
        // The eviction condition is `t < cutoff` (strictly less than).
        // A sample whose ts is exactly at the cutoff must be kept — not pruned.
        // This pins the `<` and prevents anyone from "tightening" it to `<=`.
        let mut w = SampleWindow::new(10); // window_ms = 10_000
        w.push(50.0, 0); // would be evicted under strict-less than 10_000
        w.push(99.0, 10_000); // ts == cutoff: STRICT < keeps it
                              // After the push at ts=10_000, cutoff = 10_000 - 10_000 = 0.
                              // Sample at ts=0: 0 < 0 is false ⇒ retained. So the 50.0 is still in.
                              // all_satisfy(>= 90) must be false because 50.0 < 90.
        assert!(!w.all_satisfy(|v| v >= 90.0));
    }
}

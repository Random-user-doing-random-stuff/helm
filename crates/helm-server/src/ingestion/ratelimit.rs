//! Per-key token-bucket rate limiter for gRPC ingestion.
//!
//! Why hand-rolled instead of `tower-governor`: the limit we want is **per
//! device**, and a device's identity is only known *after* we resolve its mTLS
//! client cert (or dev headers) inside the handler — not at the tower layer,
//! where the natural key is the peer IP. So each RPC checks explicitly, keyed
//! by the resolved identity. It's a classic token bucket: `capacity` tokens
//! (the burst) that refill at `refill_per_sec`; a call costs one token and is
//! rejected when the bucket is empty.
//!
//! This caps a misbehaving agent (e.g. one stuck reconnecting in a hot loop)
//! without penalising the rest of the fleet — each key has its own bucket.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

#[derive(Debug)]
pub struct RateLimiter {
    /// Max tokens (the burst allowance). `0` disables the limiter.
    capacity: f64,
    /// Tokens replenished per second.
    refill_per_sec: f64,
    /// Soft cap on tracked keys. When exceeded, idle (fully-refilled) buckets
    /// are evicted so a flood of distinct keys — e.g. spoofed hostnames in
    /// insecure mode — can't grow the map without bound.
    max_keys: usize,
    buckets: Mutex<HashMap<String, Bucket>>,
}

#[derive(Debug, Clone, Copy)]
struct Bucket {
    tokens: f64,
    last: Instant,
}

impl RateLimiter {
    pub fn new(capacity: u32, refill_per_sec: f64) -> Self {
        Self {
            capacity: f64::from(capacity),
            refill_per_sec,
            max_keys: 50_000,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// A limiter that never rejects — used when rate limiting is disabled in
    /// config (`burst = 0`) and as a convenient default in tests.
    pub fn disabled() -> Self {
        Self::new(0, 0.0)
    }

    pub fn is_enabled(&self) -> bool {
        self.capacity > 0.0
    }

    /// Returns `true` if the call is allowed (a token was consumed), `false` if
    /// it should be rejected. A disabled limiter always allows.
    pub fn check(&self, key: &str) -> bool {
        self.check_at(key, Instant::now())
    }

    /// Time-injectable core, separated so tests can drive the clock
    /// deterministically instead of sleeping.
    pub(crate) fn check_at(&self, key: &str, now: Instant) -> bool {
        if !self.is_enabled() {
            return true;
        }

        let mut buckets = self.buckets.lock().expect("ratelimit mutex poisoned");

        // Bound memory: if we're at the cap and this is a new key, drop buckets
        // that have fully refilled (idle). If none are idle we fail open rather
        // than reject a legitimate caller.
        if buckets.len() >= self.max_keys && !buckets.contains_key(key) {
            buckets.retain(|_, b| {
                Self::refilled(b, now, self.refill_per_sec, self.capacity) < self.capacity
            });
        }

        let bucket = buckets.entry(key.to_owned()).or_insert(Bucket {
            tokens: self.capacity,
            last: now,
        });

        bucket.tokens = Self::refilled(bucket, now, self.refill_per_sec, self.capacity);
        bucket.last = now;

        if bucket.tokens >= 1.0 {
            bucket.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    /// Tokens a bucket would hold at `now`, capped at `capacity`. `Instant`
    /// subtraction is saturating so a clock that appears to go backwards (or a
    /// `now` before `last`) yields zero elapsed rather than panicking.
    fn refilled(b: &Bucket, now: Instant, refill_per_sec: f64, capacity: f64) -> f64 {
        let elapsed = now.saturating_duration_since(b.last).as_secs_f64();
        (b.tokens + elapsed * refill_per_sec).min(capacity)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn disabled_always_allows() {
        let rl = RateLimiter::disabled();
        for _ in 0..1000 {
            assert!(rl.check("device"));
        }
    }

    #[test]
    fn allows_up_to_burst_then_rejects() {
        let rl = RateLimiter::new(5, 1.0);
        let t0 = Instant::now();
        for i in 0..5 {
            assert!(
                rl.check_at("device", t0),
                "call {i} within burst should pass"
            );
        }
        assert!(
            !rl.check_at("device", t0),
            "6th call in the same instant is rejected"
        );
    }

    #[test]
    fn refills_over_time() {
        let rl = RateLimiter::new(5, 1.0);
        let t0 = Instant::now();
        for _ in 0..5 {
            assert!(rl.check_at("device", t0));
        }
        assert!(!rl.check_at("device", t0));

        // Two seconds later, ~2 tokens have refilled.
        let t2 = t0 + Duration::from_secs(2);
        assert!(rl.check_at("device", t2));
        assert!(rl.check_at("device", t2));
        assert!(!rl.check_at("device", t2));
    }

    #[test]
    fn keys_are_independent() {
        let rl = RateLimiter::new(1, 0.0);
        let t0 = Instant::now();
        assert!(rl.check_at("a", t0));
        assert!(!rl.check_at("a", t0), "a is now exhausted");
        assert!(rl.check_at("b", t0), "b has its own bucket");
    }

    #[test]
    fn idle_refill_caps_at_capacity() {
        let rl = RateLimiter::new(3, 100.0);
        let t0 = Instant::now();
        assert!(rl.check_at("device", t0)); // create + consume one → 2 left

        // Idle an hour. Refill would be enormous, but must cap at capacity (3),
        // so we get exactly 3 calls and then a rejection — not an unbounded burst.
        let later = t0 + Duration::from_secs(3600);
        assert!(rl.check_at("device", later));
        assert!(rl.check_at("device", later));
        assert!(rl.check_at("device", later));
        assert!(
            !rl.check_at("device", later),
            "tokens cap at capacity after idle"
        );
    }
}

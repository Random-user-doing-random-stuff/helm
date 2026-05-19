use sysinfo::System;

pub fn usage(sys: &System) -> (u64, u64, f32) {
    let used = sys.used_memory();
    let total = sys.total_memory();
    let pct = if total > 0 {
        (used as f64 / total as f64 * 100.0) as f32
    } else {
        0.0
    };
    (used, total, pct)
}

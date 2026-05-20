use sysinfo::Disks;

/// Usage of the root partition. Returns (used_bytes, total_bytes, pct).
pub fn root_usage() -> (u64, u64, f32) {
    let disks = Disks::new_with_refreshed_list();
    let root = disks
        .iter()
        .find(|d| d.mount_point() == std::path::Path::new("/"));
    match root {
        Some(d) => {
            let total = d.total_space();
            let avail = d.available_space();
            let used = total.saturating_sub(avail);
            let pct = if total > 0 {
                (used as f64 / total as f64 * 100.0) as f32
            } else {
                0.0
            };
            (used, total, pct)
        }
        None => (0, 0, 0.0),
    }
}

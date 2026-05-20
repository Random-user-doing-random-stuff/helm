#[cfg(target_os = "linux")]
use std::fs;

/// Read /sys/class/thermal/thermal_zone*/temp on Linux. Returns (cpu, max) °C.
pub fn read() -> (Option<f32>, Option<f32>) {
    #[cfg(target_os = "linux")]
    {
        let mut temps = vec![];
        let Ok(entries) = fs::read_dir("/sys/class/thermal") else {
            return (None, None);
        };
        for e in entries.flatten() {
            let path = e.path();
            if !path
                .file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with("thermal_zone"))
                .unwrap_or(false)
            {
                continue;
            }
            let temp_path = path.join("temp");
            if let Ok(s) = fs::read_to_string(&temp_path) {
                if let Ok(raw) = s.trim().parse::<i32>() {
                    temps.push(raw as f32 / 1000.0);
                }
            }
        }
        if temps.is_empty() {
            return (None, None);
        }
        let cpu = temps.first().copied();
        let max = temps.into_iter().fold(f32::MIN, f32::max);
        (cpu, Some(max))
    }
    #[cfg(not(target_os = "linux"))]
    {
        (None, None)
    }
}

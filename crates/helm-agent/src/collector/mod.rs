mod cpu;
mod disk;
mod memory;
mod network;
mod thermal;

use chrono::{DateTime, Utc};
use sysinfo::System;
use tokio::sync::Mutex;

/// One snapshot of device telemetry.
#[derive(Debug, Clone)]
pub struct Sample {
    pub ts: DateTime<Utc>,
    pub cpu_pct: f32,
    pub mem_used_bytes: u64,
    pub mem_total_bytes: u64,
    pub mem_pct: f32,
    pub disk_used_bytes: u64,
    pub disk_total_bytes: u64,
    pub disk_pct: f32,
    pub temp_cpu_c: Option<f32>,
    pub temp_max_c: Option<f32>,
    pub uptime_seconds: u64,
}

pub struct Collector {
    sys: Mutex<System>,
}

impl Collector {
    pub fn new() -> Self {
        let mut sys = System::new();
        sys.refresh_all();
        Self {
            sys: Mutex::new(sys),
        }
    }

    pub async fn sample(&self) -> Sample {
        let mut sys = self.sys.lock().await;
        sys.refresh_cpu_all();
        sys.refresh_memory();

        let cpu_pct = cpu::global_usage(&sys);
        let (mem_used, mem_total, mem_pct) = memory::usage(&sys);
        let (disk_used, disk_total, disk_pct) = disk::root_usage();
        let (temp_cpu, temp_max) = thermal::read();

        Sample {
            ts: Utc::now(),
            cpu_pct,
            mem_used_bytes: mem_used,
            mem_total_bytes: mem_total,
            mem_pct,
            disk_used_bytes: disk_used,
            disk_total_bytes: disk_total,
            disk_pct,
            temp_cpu_c: temp_cpu,
            temp_max_c: temp_max,
            uptime_seconds: System::uptime(),
        }
    }
}

impl Default for Collector {
    fn default() -> Self {
        Self::new()
    }
}

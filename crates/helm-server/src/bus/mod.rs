//! In-process event bus for fanout of real-time updates to WebSocket clients.

use tokio::sync::broadcast;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub enum Event {
    MetricSample {
        tenant_id: Uuid,
        device_id: Uuid,
        cpu_pct: Option<f32>,
        mem_pct: Option<f32>,
        ts_unix_ms: i64,
    },
    StatusChanged {
        tenant_id: Uuid,
        device_id: Uuid,
        status: String,
    },
    AlertFired {
        tenant_id: Uuid,
        alert_id: Uuid,
        severity: String,
    },
}

pub struct Bus {
    tx: broadcast::Sender<Event>,
}

impl Bus {
    pub fn new(capacity: usize) -> Self {
        let (tx, _) = broadcast::channel(capacity);
        Self { tx }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.tx.subscribe()
    }

    pub fn publish(&self, e: Event) {
        let _ = self.tx.send(e);
    }
}

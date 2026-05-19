//! WebSocket endpoint for real-time dashboard updates.

use crate::bus::Event;
use crate::AppState;
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Response,
};
use futures::{SinkExt, StreamExt};

pub async fn handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    ws.on_upgrade(move |socket| handle_socket(socket, state))
}

async fn handle_socket(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.bus.subscribe();

    let send_task = tokio::spawn(async move {
        while let Ok(evt) = rx.recv().await {
            let payload = match &evt {
                Event::MetricSample { tenant_id, device_id, cpu_pct, mem_pct, ts_unix_ms } => {
                    serde_json::json!({
                        "type": "metric",
                        "tenant_id": tenant_id,
                        "device_id": device_id,
                        "cpu_pct": cpu_pct,
                        "mem_pct": mem_pct,
                        "ts": ts_unix_ms,
                    })
                }
                Event::StatusChanged { tenant_id, device_id, status } => serde_json::json!({
                    "type": "status",
                    "tenant_id": tenant_id,
                    "device_id": device_id,
                    "status": status,
                }),
                Event::AlertFired { tenant_id, alert_id, severity } => serde_json::json!({
                    "type": "alert",
                    "tenant_id": tenant_id,
                    "alert_id": alert_id,
                    "severity": severity,
                }),
            };
            if sender.send(Message::Text(payload.to_string())).await.is_err() {
                break;
            }
        }
    });

    // Drain incoming (we only use this channel server→client for now).
    while let Some(Ok(msg)) = receiver.next().await {
        if matches!(msg, Message::Close(_)) {
            break;
        }
    }

    send_task.abort();
}

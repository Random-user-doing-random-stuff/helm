//! WebSocket endpoint for real-time dashboard updates.
//!
//! Auth: pass JWT as `?token=…` query param (browser WebSocket API can't set
//! custom headers). Events are filtered by tenant.

use crate::auth::jwt;
use crate::bus::Event;
use crate::AppState;
use axum::{
    extract::{
        ws::{Message, Utf8Bytes, WebSocket, WebSocketUpgrade},
        Query, State,
    },
    http::StatusCode,
    response::{IntoResponse, Response},
};
use futures::{SinkExt, StreamExt};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct WsQuery {
    token: Option<String>,
}

pub async fn handler(
    ws: WebSocketUpgrade,
    Query(q): Query<WsQuery>,
    State(state): State<AppState>,
) -> Response {
    let token = match q.token {
        Some(t) => t,
        None => return (StatusCode::UNAUTHORIZED, "missing token").into_response(),
    };
    let claims = match jwt::verify(&state.cfg.jwt_secret, &token) {
        Ok(c) => c,
        Err(_) => return (StatusCode::UNAUTHORIZED, "invalid token").into_response(),
    };

    let tenant_id = claims.tid;
    ws.on_upgrade(move |socket| handle_socket(socket, state, tenant_id))
}

async fn handle_socket(socket: WebSocket, state: AppState, tenant_id: uuid::Uuid) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.bus.subscribe();

    let shutdown = state.shutdown.clone();

    let send_task = tokio::spawn({
        let shutdown = shutdown.clone();
        async move {
            // Application-level keepalive: the browser can't see WS ping/pong
            // frames, so an abruptly-killed server (no close frame) would leave
            // the socket looking "open" until a TCP timeout. Sending a periodic
            // `ping` lets the client flip to disconnected via a staleness timer.
            let mut keepalive = tokio::time::interval(std::time::Duration::from_secs(10));
            keepalive.tick().await; // consume the immediate first tick
            loop {
                let evt = tokio::select! {
                    // On server shutdown, send a close frame so the dashboard
                    // reconnects cleanly instead of the socket being reset.
                    _ = shutdown.cancelled() => {
                        let _ = sender.send(Message::Close(None)).await;
                        break;
                    }
                    _ = keepalive.tick() => {
                        if sender
                            .send(Message::Text(Utf8Bytes::from("{\"type\":\"ping\"}")))
                            .await
                            .is_err()
                        {
                            break;
                        }
                        continue;
                    }
                    r = rx.recv() => match r {
                        Ok(e) => e,
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(_) => break,
                    },
                };
                let payload = match &evt {
                    Event::MetricSample {
                        tenant_id: t,
                        device_id,
                        cpu_pct,
                        mem_pct,
                        ts_unix_ms,
                    } => {
                        if *t != tenant_id {
                            continue;
                        }
                        serde_json::json!({
                            "type": "metric",
                            "device_id": device_id,
                            "cpu_pct": cpu_pct,
                            "mem_pct": mem_pct,
                            "ts": ts_unix_ms,
                        })
                    }
                    Event::StatusChanged {
                        tenant_id: t,
                        device_id,
                        status,
                    } => {
                        if *t != tenant_id {
                            continue;
                        }
                        serde_json::json!({
                            "type": "status",
                            "device_id": device_id,
                            "status": status,
                        })
                    }
                    Event::AlertFired {
                        tenant_id: t,
                        alert_id,
                        severity,
                    } => {
                        if *t != tenant_id {
                            continue;
                        }
                        serde_json::json!({
                            "type": "alert",
                            "alert_id": alert_id,
                            "severity": severity,
                        })
                    }
                };
                if sender
                    .send(Message::Text(Utf8Bytes::from(payload.to_string())))
                    .await
                    .is_err()
                {
                    break;
                }
            }
        }
    });

    // Inbound: stop on a client close frame or on server shutdown.
    loop {
        tokio::select! {
            _ = shutdown.cancelled() => break,
            msg = receiver.next() => match msg {
                Some(Ok(Message::Close(_))) | None => break,
                Some(Ok(_)) => {}
                Some(Err(_)) => break,
            },
        }
    }

    send_task.abort();
}

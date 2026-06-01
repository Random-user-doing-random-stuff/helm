//! Alert engine. Consumes the in-process bus, evaluates active rules against
//! sliding metric windows, and writes firing alerts to `helm.alerts`.
//!
//! Design choices:
//!   - Rules are reloaded periodically (every 30s) from `helm.alert_rules`.
//!   - State is kept in memory keyed by (rule, device): a small ring of
//!     recent samples covering the rule's `window_seconds`.
//!   - "Fires" only when all samples in the window satisfy the predicate.
//!     This avoids flapping from a single spike.
//!   - Dedup by `dedup_key = rule_id:device_id`. While `state='firing'` we
//!     don't insert a new alert row; on resolve, we close it.

mod rules;
mod state;

use crate::bus::Event;
use crate::AppState;
use std::collections::HashMap;
use std::time::Duration;
use uuid::Uuid;

const RULE_RELOAD_INTERVAL: Duration = Duration::from_secs(30);

pub async fn run(state: AppState) -> anyhow::Result<()> {
    let mut rule_set = rules::load(&state.db).await.unwrap_or_default();
    let mut last_reload = std::time::Instant::now();
    let mut windows: HashMap<(Uuid, Uuid), state::SampleWindow> = HashMap::new();

    let mut rx = state.bus.subscribe();

    tracing::info!(rules = rule_set.len(), "alert engine started");

    loop {
        // Reload rules periodically.
        if last_reload.elapsed() >= RULE_RELOAD_INTERVAL {
            match rules::load(&state.db).await {
                Ok(rs) => {
                    if rs.len() != rule_set.len() {
                        tracing::info!(count = rs.len(), "reloaded alert rules");
                    }
                    rule_set = rs;
                }
                Err(e) => tracing::warn!(error = %e, "rule reload failed"),
            }
            last_reload = std::time::Instant::now();
        }

        let event = tokio::select! {
            _ = state.shutdown.cancelled() => {
                tracing::info!("alert engine stopping");
                break;
            }
            r = rx.recv() => match r {
                Ok(e) => e,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                    tracing::warn!(skipped = n, "alert engine lagging");
                    continue;
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
            },
        };

        let Event::MetricSample {
            tenant_id,
            device_id,
            cpu_pct,
            mem_pct,
            ts_unix_ms,
        } = event
        else {
            continue;
        };

        for rule in rule_set.iter().filter(|r| r.tenant_id == tenant_id) {
            let value = match rule.metric.as_str() {
                "cpu_pct" => cpu_pct,
                "mem_pct" => mem_pct,
                _ => continue, // unsupported metric for now
            };
            let Some(v) = value else { continue };

            let key = (rule.id, device_id);
            let window = windows
                .entry(key)
                .or_insert_with(|| state::SampleWindow::new(rule.window_seconds));
            window.push(v as f64, ts_unix_ms);

            let sustained = window.all_satisfy(|x| rule.predicate_holds(x));
            let dedup_key = format!("{}:{}", rule.id, device_id);

            if sustained {
                if let Err(e) = fire_alert(&state, rule, device_id, v as f64, &dedup_key).await {
                    tracing::warn!(error = %e, rule = %rule.id, "fire failed");
                }
            } else {
                if let Err(e) = resolve_alert(&state, &dedup_key).await {
                    tracing::warn!(error = %e, "resolve failed");
                }
            }
        }
    }
    Ok(())
}

async fn fire_alert(
    state: &AppState,
    rule: &rules::Rule,
    device_id: Uuid,
    value: f64,
    dedup_key: &str,
) -> anyhow::Result<()> {
    // Skip if there's already a firing alert with this dedup key.
    let existing: Option<Uuid> = sqlx::query_scalar(
        r#"SELECT id FROM helm.alerts
            WHERE tenant_id = $1 AND dedup_key = $2 AND state = 'firing'
            LIMIT 1"#,
    )
    .bind(rule.tenant_id)
    .bind(dedup_key)
    .fetch_optional(&state.db)
    .await?;

    if existing.is_some() {
        return Ok(());
    }

    let alert_id: Uuid = sqlx::query_scalar(
        r#"INSERT INTO helm.alerts
            (tenant_id, rule_id, device_id, severity, state,
             title, trigger_value, trigger_context, dedup_key)
            VALUES ($1, $2, $3, $4::helm.alert_severity, 'firing',
                    $5, $6, $7, $8)
           RETURNING id"#,
    )
    .bind(rule.tenant_id)
    .bind(rule.id)
    .bind(device_id)
    .bind(&rule.severity)
    .bind(&rule.name)
    .bind(value)
    .bind(serde_json::json!({
        "metric": rule.metric,
        "operator": rule.operator,
        "threshold": rule.threshold,
        "window_seconds": rule.window_seconds,
    }))
    .bind(dedup_key)
    .fetch_one(&state.db)
    .await?;

    tracing::warn!(
        alert_id = %alert_id,
        rule = %rule.name,
        device = %device_id,
        value,
        threshold = rule.threshold,
        "alert fired"
    );

    state.bus.publish(Event::AlertFired {
        tenant_id: rule.tenant_id,
        alert_id,
        severity: rule.severity.clone(),
    });

    Ok(())
}

async fn resolve_alert(state: &AppState, dedup_key: &str) -> anyhow::Result<()> {
    let _ = sqlx::query(
        r#"UPDATE helm.alerts
              SET state = 'resolved', resolved_at = now()
            WHERE dedup_key = $1 AND state = 'firing'"#,
    )
    .bind(dedup_key)
    .execute(&state.db)
    .await?;
    Ok(())
}

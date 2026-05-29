//! Enrollment handler: validate token, sign CSR, persist device.

use crate::storage;
use crate::AppState;
use helm_proto::v1::{EnrollRequest, EnrollResponse};
use sha2::{Digest, Sha256};

pub async fn handle(state: &AppState, req: EnrollRequest) -> anyhow::Result<EnrollResponse> {
    if req.enrollment_token.is_empty() {
        anyhow::bail!("enrollment_token required");
    }
    if req.hostname.is_empty() {
        anyhow::bail!("hostname required");
    }
    if req.csr_pem.is_empty() {
        anyhow::bail!("csr_pem required");
    }

    let token_hash: [u8; 32] = Sha256::digest(req.enrollment_token.as_bytes()).into();

    // Atomically claim the token.
    let claim: Option<(uuid::Uuid, uuid::Uuid)> = sqlx::query_as(
        r#"UPDATE helm.enrollment_tokens
              SET used_at = now()
            WHERE token_hash = $1 AND used_at IS NULL AND expires_at > now()
           RETURNING id, tenant_id"#,
    )
    .bind(&token_hash[..])
    .fetch_optional(&state.db)
    .await?;

    let (token_id, tenant_id) = claim.ok_or_else(|| anyhow::anyhow!("invalid or expired token"))?;

    // Find who issued the token (used as enrolled_by).
    let issuer: uuid::Uuid =
        sqlx::query_scalar("SELECT created_by FROM helm.enrollment_tokens WHERE id = $1")
            .bind(token_id)
            .fetch_one(&state.db)
            .await?;

    let csr_pem = std::str::from_utf8(&req.csr_pem)?;
    let validity_days = state.cfg.device_cert_validity_days;
    let cert_pem = state.ca.sign_csr(csr_pem, validity_days)?;

    let fingerprint = cert_fingerprint(&cert_pem)?;
    let expires_at = chrono::Utc::now() + chrono::Duration::days(validity_days as i64);

    let device_id = storage::devices::insert_enrolled(
        &state.db,
        tenant_id,
        &req.hostname,
        &fingerprint,
        expires_at,
        issuer,
    )
    .await?;

    // Bind the token to the resulting device for audit.
    sqlx::query("UPDATE helm.enrollment_tokens SET used_by_device = $1 WHERE id = $2")
        .bind(device_id)
        .bind(token_id)
        .execute(&state.db)
        .await?;

    Ok(EnrollResponse {
        device_id: device_id.to_string(),
        cert_pem: cert_pem.into_bytes(),
        ca_bundle_pem: state.ca.cert_pem.clone().into_bytes(),
        valid_for_seconds: (validity_days as i64) * 86_400,
    })
}

/// SHA-256 of the certificate's DER, lowercase hex — the same fingerprint the
/// mTLS `identify` path computes from the peer cert. Shared with `rotate`.
pub(crate) fn cert_fingerprint(pem: &str) -> anyhow::Result<String> {
    let der = pem_to_der(pem)?;
    let digest: [u8; 32] = Sha256::digest(&der).into();
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

fn pem_to_der(pem: &str) -> anyhow::Result<Vec<u8>> {
    use base64::Engine;
    let mut in_body = false;
    let mut buf = String::new();
    for line in pem.lines() {
        if line.starts_with("-----BEGIN") {
            in_body = true;
            continue;
        }
        if line.starts_with("-----END") {
            break;
        }
        if in_body {
            buf.push_str(line.trim());
        }
    }
    Ok(base64::engine::general_purpose::STANDARD.decode(buf)?)
}

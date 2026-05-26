//! Central OpenAPI document. New endpoints must be added to `paths(...)`
//! and any new DTOs to `components(schemas(...))` — otherwise they won't
//! appear in `/docs`.

use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};

use crate::api::routes::{alert_rules, alerts, audit, auth, devices, security};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Helm API",
        version = env!("CARGO_PKG_VERSION"),
        description = "Helm fleet management — REST API for the dashboard, helmctl, and \
                       third-party integrations. Use `/api/v1/auth/login` to obtain a \
                       bearer token, then click the **Authorize** button above and paste \
                       it in as `Bearer <token>`.",
    ),
    paths(
        auth::login,
        devices::list,
        devices::get_one,
        devices::issue_command,
        devices::list_commands,
        devices::list_metrics,
        alerts::list,
        alert_rules::list,
        alert_rules::get_one,
        alert_rules::create,
        alert_rules::update,
        alert_rules::delete_one,
        alert_rules::set_enabled,
        audit::list,
        security::totp_status,
        security::totp_setup,
        security::totp_enable,
        security::totp_disable,
    ),
    components(schemas(
        auth::LoginReq,
        auth::LoginResp,
        devices::DeviceDto,
        devices::IssueCommandReq,
        devices::IssueCommandResp,
        devices::CommandDto,
        devices::MetricsResp,
        alerts::AlertDto,
        alert_rules::AlertRuleDto,
        alert_rules::AlertRuleInput,
        alert_rules::EnabledPatch,
        audit::AuditDto,
        security::TotpStatus,
        security::TotpSetupResp,
        security::TotpEnableReq,
        security::TotpDisableReq,
    )),
    modifiers(&SecurityAddon),
    tags(
        (name = "auth", description = "Login + session"),
        (name = "devices", description = "Device fleet"),
        (name = "commands", description = "Command issuance + history"),
        (name = "metrics", description = "Device time-series metrics"),
        (name = "alerts", description = "Firing / resolved alerts"),
        (name = "audit", description = "Append-only audit log"),
    )
)]
pub struct ApiDoc;

/// Registers the `bearer` HTTP security scheme so the docs UI's
/// "Authorize" button works.
struct SecurityAddon;

impl Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        let components = openapi
            .components
            .as_mut()
            .expect("paths(...) macro always builds a components section");
        components.add_security_scheme(
            "bearer",
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .bearer_format("JWT")
                    .build(),
            ),
        );
    }
}

//! Central OpenAPI document. New endpoints must be added to `paths(...)`
//! and any new DTOs to `components(schemas(...))` — otherwise they won't
//! appear in `/docs`.

use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};

use crate::api::routes::{
    agent_releases, alert_rules, alerts, audit, auth, commands, devices, scripts, security,
    tenants, users,
};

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
        commands::bulk,
        agent_releases::list,
        alerts::list,
        alert_rules::list,
        alert_rules::get_one,
        alert_rules::create,
        alert_rules::update,
        alert_rules::delete_one,
        alert_rules::set_enabled,
        audit::list,
        scripts::list,
        scripts::get_one,
        scripts::create,
        scripts::update,
        scripts::archive,
        security::totp_status,
        security::totp_setup,
        security::totp_enable,
        security::totp_disable,
        tenants::me,
        users::list,
        users::me,
        users::get_one,
        users::invite,
        users::set_role,
        users::deactivate,
        users::reactivate,
        users::reset_password,
    ),
    components(schemas(
        auth::LoginReq,
        auth::LoginResp,
        devices::DeviceDto,
        devices::IssueCommandReq,
        devices::IssueCommandResp,
        devices::CommandDto,
        devices::MetricsResp,
        commands::BulkCommandReq,
        commands::BulkCommandResp,
        commands::BulkResult,
        agent_releases::AgentReleaseDto,
        alerts::AlertDto,
        alert_rules::AlertRuleDto,
        alert_rules::AlertRuleInput,
        alert_rules::EnabledPatch,
        audit::AuditDto,
        scripts::ScriptDto,
        scripts::ScriptInput,
        security::TotpStatus,
        security::TotpSetupResp,
        security::TotpEnableReq,
        security::TotpDisableReq,
        tenants::TenantDto,
        users::UserDto,
        users::InviteReq,
        users::RolePatch,
        users::PasswordResetReq,
    )),
    modifiers(&SecurityAddon),
    tags(
        (name = "auth", description = "Login + session"),
        (name = "devices", description = "Device fleet"),
        (name = "commands", description = "Command issuance + history"),
        (name = "metrics", description = "Device time-series metrics"),
        (name = "alerts", description = "Firing / resolved alerts"),
        (name = "audit", description = "Append-only audit log"),
        (name = "scripts", description = "Pre-approved scripts for run_script"),
        (name = "tenants", description = "Tenant info"),
        (name = "users", description = "User management within a tenant"),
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

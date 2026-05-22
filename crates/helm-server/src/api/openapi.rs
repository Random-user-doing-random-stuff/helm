//! Central OpenAPI document. New endpoints must be added to `paths(...)`
//! and any new DTOs to `components(schemas(...))` — otherwise they won't
//! appear in `/docs`.

use utoipa::{
    openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme},
    Modify, OpenApi,
};

use crate::api::routes::{alerts, audit, auth, devices};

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
        audit::list,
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
        audit::AuditDto,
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

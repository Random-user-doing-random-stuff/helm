DROP FUNCTION IF EXISTS helm.touch_updated_at();

DROP TYPE IF EXISTS helm.audit_action;
DROP TYPE IF EXISTS helm.alert_state;
DROP TYPE IF EXISTS helm.alert_severity;
DROP TYPE IF EXISTS helm.user_role;
DROP TYPE IF EXISTS helm.command_kind;
DROP TYPE IF EXISTS helm.command_status;
DROP TYPE IF EXISTS helm.device_status;

DROP SCHEMA IF EXISTS helm_internal CASCADE;
DROP SCHEMA IF EXISTS helm_metrics CASCADE;
DROP SCHEMA IF EXISTS helm CASCADE;

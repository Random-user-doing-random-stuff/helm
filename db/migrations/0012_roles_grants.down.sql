REVOKE ALL ON ALL TABLES IN SCHEMA helm, helm_metrics, helm_internal FROM helm_app, helm_readonly;
REVOKE ALL ON SCHEMA helm, helm_metrics, helm_internal FROM helm_app, helm_readonly;

DROP ROLE IF EXISTS helm_readonly;
DROP ROLE IF EXISTS helm_app;

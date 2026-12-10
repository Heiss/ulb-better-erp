-- #147 (WI-04, okf/ops/database-roles.md): run as the application's runtime
-- login by the Compose smoke in CI. Every forbidden statement must fail with
-- "insufficient privilege"; anything else stops psql (ON_ERROR_STOP) and
-- fails the job. The same rules run in `tests/runtime_role.rs`.
\set ON_ERROR_STOP 1
DO $$
BEGIN
  IF (SELECT rolsuper OR rolcreaterole OR rolcreatedb FROM pg_roles WHERE rolname = current_user) THEN
    RAISE EXCEPTION 'the runtime login % may create roles or databases or is a superuser', current_user;
  END IF;
  IF NOT pg_has_role(current_user, 'ulb_runtime', 'MEMBER') THEN
    RAISE EXCEPTION 'the runtime login % is no member of ulb_runtime', current_user;
  END IF;
  IF EXISTS (SELECT 1 FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE n.nspname = 'public' AND pg_has_role(current_user, c.relowner, 'USAGE')) THEN
    RAISE EXCEPTION 'the runtime login % owns (or acts as owner of) a table', current_user;
  END IF;
  BEGIN ALTER TABLE artifact_events DISABLE TRIGGER ALL;
    RAISE EXCEPTION 'allowed: DISABLE TRIGGER'; EXCEPTION WHEN insufficient_privilege THEN NULL; END;
  BEGIN DROP TRIGGER artifact_events_no_change ON artifact_events;
    RAISE EXCEPTION 'allowed: DROP TRIGGER'; EXCEPTION WHEN insufficient_privilege THEN NULL; END;
  BEGIN DROP TABLE artifact_events;
    RAISE EXCEPTION 'allowed: DROP TABLE'; EXCEPTION WHEN insufficient_privilege THEN NULL; END;
  BEGIN UPDATE artifact_events SET action = 'forged';
    RAISE EXCEPTION 'allowed: UPDATE'; EXCEPTION WHEN insufficient_privilege THEN NULL; END;
  BEGIN TRUNCATE artifact_events;
    RAISE EXCEPTION 'allowed: TRUNCATE'; EXCEPTION WHEN insufficient_privilege THEN NULL; END;
  RAISE NOTICE 'runtime login % is restricted', current_user;
END $$;

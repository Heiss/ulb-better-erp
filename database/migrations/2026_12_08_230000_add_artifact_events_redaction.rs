//! GDPR redaction in the event log (#149, `okf/architecture/event-log.md`).
//!
//! * Roles `ulb_maintenance` and `ulb_runtime` (NOLOGIN), created when the
//!   migrating account may create roles; otherwise the deployment creates
//!   them (#147). Concurrent migrations of test databases share the
//!   cluster's roles, so an existing role is not an error.
//! * The append-only trigger lets exactly one UPDATE through: inside
//!   `artifact_events_redact`, which runs as the table's owner with a
//!   transaction-local flag, and only when id, artifact, actor account,
//!   action, source, external ID, times and `fields` stay the same.
//! * `artifact_events_redact` replaces the named top-level fields of
//!   `before`/`after` with "[gelöscht]", may blank `actor_name`, and appends
//!   an event `redacted` (field names and reason, no values). Only
//!   `ulb_maintenance` may execute it.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "DO $$ BEGIN
           IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = current_user AND (rolsuper OR rolcreaterole)) THEN
             BEGIN CREATE ROLE ulb_maintenance NOLOGIN; EXCEPTION WHEN duplicate_object OR unique_violation THEN NULL; END;
             BEGIN CREATE ROLE ulb_runtime NOLOGIN; EXCEPTION WHEN duplicate_object OR unique_violation THEN NULL; END;
           END IF;
         END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE OR REPLACE FUNCTION artifact_events_append_only() RETURNS trigger LANGUAGE plpgsql AS $$
         BEGIN
           IF TG_OP = 'UPDATE'
              AND current_setting('ulb.redacting', true) = 'on'
              AND current_user = (SELECT pg_get_userbyid(relowner) FROM pg_class WHERE oid = TG_RELID)
              AND (NEW.id, NEW.artifact_prefix, NEW.artifact_number, NEW.actor_id, NEW.action, NEW.source,
                   NEW.external_id, NEW.occurred_at, NEW.recorded_at, NEW.fields)
                  IS NOT DISTINCT FROM
                  (OLD.id, OLD.artifact_prefix, OLD.artifact_number, OLD.actor_id, OLD.action, OLD.source,
                   OLD.external_id, OLD.occurred_at, OLD.recorded_at, OLD.fields)
           THEN
             RETURN NEW;
           END IF;
           RAISE EXCEPTION 'artifact_events is append-only' USING ERRCODE = 'restrict_violation';
         END $$",
    )
    .statement()
    .await?;
    tx.query(
        "CREATE OR REPLACE FUNCTION artifact_events_redact(
             p_event bigint, p_fields jsonb, p_blank_actor boolean, p_reason text,
             p_actor_id bigint, p_recorded_at timestamp)
         RETURNS bigint LANGUAGE plpgsql SECURITY DEFINER SET search_path = pg_catalog, public AS $$
         DECLARE
           target artifact_events%ROWTYPE;
           marks jsonb;
           new_id bigint;
         BEGIN
           IF p_reason IS NULL OR char_length(btrim(p_reason)) < 10 THEN
             RAISE EXCEPTION 'a redaction needs a reason' USING ERRCODE = 'check_violation';
           END IF;
           IF jsonb_typeof(p_fields) IS DISTINCT FROM 'array' THEN
             RAISE EXCEPTION 'fields must be a JSON array' USING ERRCODE = 'check_violation';
           END IF;
           IF jsonb_array_length(p_fields) = 0 AND NOT p_blank_actor THEN
             RAISE EXCEPTION 'nothing to redact' USING ERRCODE = 'check_violation';
           END IF;
           SELECT * INTO target FROM artifact_events WHERE id = p_event FOR UPDATE;
           IF NOT FOUND THEN
             RAISE EXCEPTION 'no event %', p_event USING ERRCODE = 'no_data_found';
           END IF;
           SELECT coalesce(jsonb_object_agg(field, to_jsonb('[gelöscht]'::text)), '{}'::jsonb)
             INTO marks FROM jsonb_array_elements_text(p_fields) AS field;
           PERFORM set_config('ulb.redacting', 'on', true);
           UPDATE artifact_events SET
             before = CASE WHEN jsonb_typeof(before) = 'object'
                      THEN before || (SELECT coalesce(jsonb_object_agg(key, value), '{}'::jsonb)
                                      FROM jsonb_each(marks) WHERE before ? key)
                      ELSE before END,
             after = CASE WHEN jsonb_typeof(after) = 'object'
                     THEN after || (SELECT coalesce(jsonb_object_agg(key, value), '{}'::jsonb)
                                    FROM jsonb_each(marks) WHERE after ? key)
                     ELSE after END,
             actor_name = CASE WHEN p_blank_actor THEN NULL ELSE actor_name END
           WHERE id = p_event;
           PERFORM set_config('ulb.redacting', 'off', true);
           INSERT INTO artifact_events (artifact_prefix, artifact_number, actor_id, actor_name, action, source,
                                        external_id, occurred_at, recorded_at, before, after, fields)
           VALUES (target.artifact_prefix, target.artifact_number, p_actor_id, NULL, 'redacted', 'platform',
                   NULL, p_recorded_at, p_recorded_at, NULL,
                   jsonb_build_object('event', p_event, 'reason', p_reason, 'actor_name_blanked', p_blank_actor),
                   p_fields)
           RETURNING id INTO new_id;
           RETURN new_id;
         END $$",
    )
    .statement()
    .await?;
    tx.query("REVOKE ALL ON FUNCTION artifact_events_redact(bigint, jsonb, boolean, text, bigint, timestamp) FROM PUBLIC")
        .statement()
        .await?;
    tx.query(
        "DO $$ BEGIN
           IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'ulb_maintenance') THEN
             GRANT EXECUTE ON FUNCTION artifact_events_redact(bigint, jsonb, boolean, text, bigint, timestamp)
               TO ulb_maintenance;
           END IF;
         END $$",
    )
    .statement()
    .await?;
    Ok(())
}

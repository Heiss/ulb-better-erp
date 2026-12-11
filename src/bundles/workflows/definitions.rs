//! Workflows, their versions and the bindings of artifact types: read by
//! everyone signed in, changed only with [`MANAGE`](super::MANAGE). A
//! change of a definition is a new version; a stored version never
//! changes, so a document stays on the version it started with.

use laravel::db;
use serde::Serialize;
use serde_json::Value;
use ulb_bundle_workflows::{self as rules, Definition};

use super::{Workflow, WorkflowBinding, WorkflowVersion, parse_definition, require_manage};

/// A workflow in the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkflowSummary {
    pub id: u64,
    pub key: String,
    pub name: String,
    /// Its newest version.
    pub version: u64,
    /// Number of states of the newest version.
    pub states: usize,
    /// The artifact types bound to it, such as `TK`.
    pub bound_to: Vec<String>,
}

/// One version in a workflow's history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct VersionView {
    pub version: u64,
    /// RFC 3339.
    pub created_at: String,
}

/// A workflow with one of its versions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct WorkflowDetail {
    pub id: u64,
    pub key: String,
    pub name: String,
    /// The version shown.
    pub version: u64,
    /// The newest version.
    pub latest: u64,
    pub definition: Definition,
    /// Oldest first.
    pub versions: Vec<VersionView>,
    pub bound_to: Vec<String>,
}

/// An artifact type and the workflow its documents start on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BindingView {
    /// The type's prefix, such as `TK`.
    pub artifact_type: String,
    /// German name of the type.
    pub label: String,
    pub workflow_id: Option<u64>,
}

/// The stored definition of `version`; a row that no longer parses is a
/// programming error (rows are checked before they are stored).
pub(super) fn definition_of(version: &WorkflowVersion) -> laravel::Result<Definition> {
    serde_json::from_value(version.definition.0.clone())
        .map_err(|error| laravel::abort_with(500, format!("stored workflow version is broken: {error}")))
}

/// The newest version of workflow `workflow_id`.
pub(super) async fn latest(workflow_id: u64) -> laravel::Result<WorkflowVersion> {
    WorkflowVersion::query()
        .filter(WorkflowVersion::workflow_id.eq(workflow_id))
        .order_by(WorkflowVersion::version.desc())
        .first()
        .await?
        .ok_or_else(|| laravel::abort_with(500, "a workflow without a version"))
}

async fn bound_to(workflow_id: u64) -> laravel::Result<Vec<String>> {
    let mut types: Vec<String> = WorkflowBinding::query()
        .filter(WorkflowBinding::workflow_id.eq(workflow_id))
        .get()
        .await?
        .into_iter()
        .map(|binding| binding.artifact_type)
        .collect();
    types.sort();
    Ok(types)
}

/// Every workflow, by name.
///
/// # Errors
///
/// A database error.
pub async fn index() -> laravel::Result<Vec<WorkflowSummary>> {
    let mut summaries = Vec::new();
    for workflow in Workflow::query().order_by(Workflow::name).get().await? {
        let version = latest(workflow.id).await?;
        summaries.push(WorkflowSummary {
            id: workflow.id,
            states: definition_of(&version)?.states.len(),
            version: version.version,
            bound_to: bound_to(workflow.id).await?,
            key: workflow.key,
            name: workflow.name,
        });
    }
    Ok(summaries)
}

/// Workflow `workflow_id` with `version`, or with its newest version.
///
/// # Errors
///
/// `404` for an unknown workflow or version; a database error.
pub async fn show(workflow_id: u64, version: Option<u64>) -> laravel::Result<WorkflowDetail> {
    let workflow = Workflow::find(workflow_id).await?.ok_or_else(|| laravel::abort(404))?;
    let versions = WorkflowVersion::query()
        .filter(WorkflowVersion::workflow_id.eq(workflow.id))
        .order_by(WorkflowVersion::version)
        .get()
        .await?;
    let newest = versions.last().map_or(0, |row| row.version);
    let wanted = version.unwrap_or(newest);
    let shown = versions
        .iter()
        .find(|row| row.version == wanted)
        .ok_or_else(|| laravel::abort_with(404, format!("workflow has no version {wanted}")))?;
    Ok(WorkflowDetail {
        id: workflow.id,
        version: shown.version,
        latest: newest,
        definition: definition_of(shown)?,
        versions: versions
            .iter()
            .map(|row| VersionView {
                version: row.version,
                created_at: row.created_at.to_string(),
            })
            .collect(),
        bound_to: bound_to(workflow.id).await?,
        key: workflow.key,
        name: workflow.name,
    })
}

fn checked_name(name: &str) -> laravel::Result<String> {
    let name = name.trim();
    let chars = name.chars().count();
    if chars == 0 || chars > rules::MAX_LABEL_CHARS {
        return Err(laravel::abort_with(
            422,
            format!("the name needs 1 to {} characters", rules::MAX_LABEL_CHARS),
        ));
    }
    Ok(name.to_owned())
}

/// `user_id` creates workflow `key` called `name` with `definition` as
/// version 1.
///
/// # Errors
///
/// `403` without [`MANAGE`](super::MANAGE), `422` for a bad key, name or
/// definition, `409` for a key in use; a database error.
pub async fn create(user_id: u64, key: &str, name: &str, definition: &Value) -> laravel::Result<WorkflowDetail> {
    require_manage(user_id).await?;
    if !rules::valid_key(key) {
        return Err(laravel::abort_with(422, format!("`{key}` is no valid key")));
    }
    let name = checked_name(name)?;
    let definition = parse_definition(definition)?;
    let workflow = laravel::db::transaction(async |_tx| {
        // One statement: two managers creating the same key at once get
        // `409`, never the unique index's `500` (#38).
        let (user, now) = (user_id.cast_signed(), laravel::now().timestamp());
        let inserted = db::query!(
            "INSERT INTO workflows (key, name, created_by, created_at, updated_at)
             VALUES ({key}, {name}, {user}, {now}, {now}) ON CONFLICT (key) DO NOTHING"
        )
        .update()
        .await?;
        if inserted == 0 {
            return Err(laravel::abort_with(409, format!("a workflow `{key}` exists already")));
        }
        let workflow = Workflow::first_where(Workflow::key.eq(key))
            .await?
            .ok_or_else(|| laravel::abort_with(500, "the new workflow vanished"))?;
        store_version(&workflow, 1, &definition, user_id).await?;
        Ok(workflow)
    })
    .await?;
    show(workflow.id, None).await
}

/// Stores `definition` as `version` of `workflow`; `409` when that number
/// was stored meanwhile (one statement, no check-then-insert, #38).
async fn store_version(
    workflow: &Workflow,
    version: u64,
    definition: &Definition,
    user_id: u64,
) -> laravel::Result<()> {
    let json = serde_json::to_string(definition).map_err(|error| laravel::abort_with(500, error.to_string()))?;
    let (workflow_id, number, user, now) = (
        workflow.id.cast_signed(),
        version.cast_signed(),
        user_id.cast_signed(),
        laravel::now().timestamp(),
    );
    let inserted = db::query!(
        "INSERT INTO workflow_versions (workflow_id, version, definition, created_by, created_at, updated_at)
         VALUES ({workflow_id}, {number}, CAST({json} AS jsonb), {user}, {now}, {now})
         ON CONFLICT (workflow_id, version) DO NOTHING"
    )
    .update()
    .await?;
    if inserted == 0 {
        return Err(laravel::abort_with(
            409,
            "another version was stored meanwhile; reload it",
        ));
    }
    Ok(())
}

/// `user_id` stores `definition` as the next version of `workflow_id`.
/// Documents already running stay on their version.
///
/// # Errors
///
/// `404` for an unknown workflow, `403` without
/// [`MANAGE`](super::MANAGE), `422` for a bad definition, `409` when the
/// definition equals the newest version or another version was stored
/// meanwhile; a database error.
pub async fn add_version(user_id: u64, workflow_id: u64, definition: &Value) -> laravel::Result<WorkflowDetail> {
    let workflow = Workflow::find(workflow_id).await?.ok_or_else(|| laravel::abort(404))?;
    require_manage(user_id).await?;
    let definition = parse_definition(definition)?;
    let newest = latest(workflow.id).await?;
    if definition_of(&newest)? == definition {
        return Err(laravel::abort_with(409, "the definition equals the newest version"));
    }
    store_version(&workflow, newest.version + 1, &definition, user_id).await?;
    show(workflow.id, None).await
}

/// Every registered artifact type with its bound workflow, by prefix.
///
/// # Errors
///
/// A database error.
pub async fn bindings() -> laravel::Result<Vec<BindingView>> {
    let stored = WorkflowBinding::query().get().await?;
    Ok(crate::references::types()
        .into_iter()
        .map(|kind| BindingView {
            artifact_type: kind.prefix.to_owned(),
            label: kind.label.to_owned(),
            workflow_id: stored
                .iter()
                .find(|binding| binding.artifact_type == kind.prefix)
                .map(|binding| binding.workflow_id),
        })
        .collect())
}

/// `user_id` lets the documents of `artifact_type` start on
/// `workflow_id`, or on no workflow (`None`). Documents already running
/// keep their version.
///
/// # Errors
///
/// `403` without [`MANAGE`](super::MANAGE), `422` for an unknown type or
/// workflow; a database error.
pub async fn bind(user_id: u64, artifact_type: &str, workflow_id: Option<u64>) -> laravel::Result<Vec<BindingView>> {
    require_manage(user_id).await?;
    let Some(kind) = crate::references::type_of(artifact_type) else {
        return Err(laravel::abort_with(422, format!("no artifact type `{artifact_type}`")));
    };
    if let Some(id) = workflow_id
        && Workflow::find(id).await?.is_none()
    {
        return Err(laravel::abort_with(422, format!("no workflow {id}")));
    }
    // One statement each, so two managers binding the same type at once
    // cannot both insert (found with #38: delete-then-insert answered 500).
    let (prefix, now) = (kind.prefix, laravel::now().timestamp());
    match workflow_id {
        Some(workflow_id) => {
            let workflow_id = workflow_id.cast_signed();
            db::query!(
                "INSERT INTO workflow_bindings (artifact_type, workflow_id, created_at, updated_at)
                 VALUES ({prefix}, {workflow_id}, {now}, {now})
                 ON CONFLICT (artifact_type) DO UPDATE SET workflow_id = EXCLUDED.workflow_id, updated_at = {now}"
            )
            .insert()
            .await?;
        }
        None => {
            WorkflowBinding::query()
                .filter(WorkflowBinding::artifact_type.eq(prefix))
                .delete()
                .await?;
        }
    }
    bindings().await
}

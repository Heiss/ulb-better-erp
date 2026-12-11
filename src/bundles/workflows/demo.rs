//! Demo set `workflows`: a review workflow for tickets, created through the
//! same functions as the commands, bound to the type `TK`, and one demo
//! ticket submitted for review, so every table of the bundle holds rows
//! and the approval is left for whoever tries the demo.

use serde_json::{Value, json};

use super::{KEY, Workflow, WorkflowDocument, bind, create, transition};
use crate::identity::demo::account;
use crate::registry::demo::{DemoContext, DemoFuture, DemoSet};

/// The artifact type the demo binds: tickets.
const TICKETS: &str = "TK";

/// Key of the demo workflow.
pub const DEMO_KEY: &str = "pruefung";

inventory::submit! {
    DemoSet {
        key: KEY,
        depends_on: &["core-identity", "core-roles", "tickets"],
        description: "A review workflow (Entwurf, In Prüfung, Freigegeben) for tickets, one ticket submitted",
        seed: seed_workflows,
    }
}

/// The demo workflow: draft, review, approved, with a global reopen.
#[must_use]
pub fn review() -> Value {
    json!({
        "states": [
            { "key": "entwurf", "label": "Entwurf", "category": "todo" },
            { "key": "pruefung", "label": "In Prüfung", "category": "in_progress" },
            { "key": "freigegeben", "label": "Freigegeben", "category": "done" }
        ],
        "initial": "entwurf",
        "transitions": [
            { "key": "einreichen", "label": "Zur Prüfung geben", "from": ["entwurf"], "to": "pruefung",
              "post_functions": [{ "type": "assign_to_actor" }] },
            { "key": "freigeben", "label": "Freigeben", "from": ["pruefung"], "to": "freigegeben",
              "conditions": [{ "type": "permission", "key": "workflows.manage" }],
              "post_functions": [{ "type": "set_resolution", "value": "Freigegeben" },
                { "type": "feedback", "message": "Ihre Anfrage {{artifact}} ist {{state}}." }] },
            { "key": "zurueckweisen", "label": "Zurückweisen", "from": ["pruefung"], "to": "entwurf",
              "validators": [{ "type": "comment" }], "post_functions": [{ "type": "unassign" }] },
            { "key": "wieder_oeffnen", "label": "Wieder öffnen", "to": "entwurf",
              "post_functions": [{ "type": "clear_resolution" }] }
        ]
    })
}

/// The demo ticket that runs on the demo workflow, and who submits it.
const DEMO_TICKET: (&str, &str) = ("Titel doppelt im Katalog", "ben.schulz@example.org");

fn seed_workflows(_: &DemoContext) -> DemoFuture<'_> {
    Box::pin(async {
        let admin = account(crate::identity::demo::ADMIN).await?;
        let workflow = match Workflow::first_where(Workflow::key.eq(DEMO_KEY)).await? {
            Some(workflow) => workflow.id,
            None => create(admin.id, DEMO_KEY, "Prüfung mit Freigabe", &review()).await?.id,
        };
        bind(admin.id, TICKETS, Some(workflow)).await?;
        let (subject, submitter) = DEMO_TICKET;
        let ticket = crate::bundles::tickets::Ticket::first_where(crate::bundles::tickets::Ticket::subject.eq(subject))
            .await?
            .ok_or_else(|| laravel::abort_with(500, format!("demo ticket `{subject}` is missing")))?;
        let artifact = format!("{TICKETS}-{}", ticket.id);
        if WorkflowDocument::first_where(WorkflowDocument::artifact.eq(artifact.as_str()))
            .await?
            .is_none()
        {
            let submitter = account(submitter).await?;
            transition(submitter.id, &artifact, "einreichen", Some("Bitte prüfen.".to_owned())).await?;
        }
        Ok(())
    })
}

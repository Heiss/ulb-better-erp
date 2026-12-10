//! Tickets as artifacts with IDs `TK-<id>` (#11 references): a badge for
//! every ticket the viewer may see (its requester and everyone who sees
//! its space), nothing for the rest.

use ulb_bundle_tickets::rules::PREFIX;
use ulb_core::InformationClass;

use super::{KEY, Ticket, role_of, switched_off_spaces};
use crate::references::{ArtifactType, Badge, Lookup, ResolveFuture};

inventory::submit! {
    ArtifactType {
        prefix: PREFIX,
        bundle: KEY,
        label: "Ticket",
        class: InformationClass::V2,
        resolve,
    }
}

fn resolve(lookup: Lookup) -> ResolveFuture {
    Box::pin(async move {
        let tickets = Ticket::query().filter(Ticket::id.is_in(&lookup.numbers)).get().await?;
        // A switched-off space shows none of its tickets, also as a badge (T5).
        let off = switched_off_spaces().await?;
        let mut badges = Vec::with_capacity(tickets.len());
        for ticket in tickets {
            if !off.contains(&ticket.space_id) && role_of(lookup.user_id, &ticket).await?.is_some() {
                badges.push((
                    ticket.id,
                    Badge {
                        title: ticket.subject.clone(),
                        summary: format!("Ticket, Status {}", ticket.status),
                        url: format!("/tickets/{}", ticket.id),
                        class: InformationClass::V2,
                    },
                ));
            }
        }
        Ok(badges)
    })
}

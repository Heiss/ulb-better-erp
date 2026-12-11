//! Demo set `tickets`: an open desk in two demo spaces, a portal request
//! with an answer of the team and a request that came in by mail; the
//! answered request is held by the team member who answered (#52).

use laravel::model::create;
use ulb_bundle_tickets::rules::Side;

use super::routing::TicketAssignment;
use super::{Channel, KEY, Requester, Ticket, TicketDesk, add_entry, open_ticket};
use crate::identity::demo::account;
use crate::registry::demo::{DemoContext, DemoFuture, DemoSet};
use crate::spaces::Space;

/// Space and the name of its desk.
const DESKS: [(&str, &str); 2] = [
    ("Katalogdienste", "Anfragen an die Katalogdienste"),
    ("Digitale Sammlungen", "Digitalisierungswünsche"),
];

/// One demo request: space, requester, subject, body, then the team's answer.
struct DemoTicket {
    space: &'static str,
    requester: DemoRequester,
    subject: &'static str,
    body: &'static str,
    answer: Option<(&'static str, &'static str)>,
}

enum DemoRequester {
    Account(&'static str),
    Email(&'static str),
}

const TICKETS: [DemoTicket; 2] = [
    DemoTicket {
        space: "Katalogdienste",
        requester: DemoRequester::Account("eva.lindner@example.org"),
        subject: "Titel doppelt im Katalog",
        body: "Der Titel \"Westfälische Stadtgeschichte\" erscheint zweimal in der Trefferliste.",
        answer: Some((
            "ben.schulz@example.org",
            "Danke für den Hinweis, wir führen die beiden Aufnahmen zusammen.",
        )),
    },
    DemoTicket {
        space: "Digitale Sammlungen",
        requester: DemoRequester::Email("leser@example.org"),
        subject: "Digitalisat einer Karte gewünscht",
        body: "Könnten Sie die Stadtkarte von 1850 aus dem Lesesaal digitalisieren?",
        answer: None,
    },
];

inventory::submit! {
    DemoSet {
        key: KEY,
        depends_on: &["core-identity", "core-spaces"],
        description: "Open desks in two spaces, a portal request with an answer and its holder, and a mail request",
        seed: seed_tickets,
    }
}

async fn space(name: &str) -> laravel::Result<Space> {
    Space::first_where(Space::name.eq(name))
        .await?
        .ok_or_else(|| laravel::abort_with(500, format!("demo space `{name}` is missing")))
}

fn seed_tickets(_: &DemoContext) -> DemoFuture<'_> {
    Box::pin(async {
        for (name, desk) in DESKS {
            let space = space(name).await?;
            if TicketDesk::query()
                .filter(TicketDesk::space_id.eq(space.id))
                .count()
                .await?
                == 0
            {
                create!(TicketDesk {
                    space_id: space.id,
                    name: desk,
                    open: true
                })
                .await?;
            }
        }
        for demo in TICKETS {
            let space = space(demo.space).await?;
            if Ticket::query()
                .filter(Ticket::space_id.eq(space.id))
                .filter(Ticket::subject.eq(demo.subject))
                .count()
                .await?
                > 0
            {
                continue;
            }
            let (requester, channel) = match demo.requester {
                DemoRequester::Account(email) => (Requester::Account(account(email).await?.id), Channel::Portal),
                DemoRequester::Email(address) => (Requester::Email(address.to_owned()), Channel::Mail),
            };
            let ticket = open_ticket(space.id, requester, demo.subject, demo.body, channel).await?;
            if let Some((email, body)) = demo.answer {
                let member = account(email).await?.id;
                add_entry(&ticket, Side::Team, member, body).await?;
                create!(TicketAssignment {
                    ticket_id: ticket.id,
                    assignee_id: member
                })
                .await?;
            }
        }
        Ok(())
    })
}

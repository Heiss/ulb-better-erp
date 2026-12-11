//! Information class of the tickets' rows (SEC-01, `okf/architecture/zones.md`).

use ulb_core::{Classified, InformationClass};

use super::{Ticket, TicketDesk, TicketEntry, TicketTextBlock};

/// A desk names a space's service to requesters: intranet data.
impl Classified for TicketDesk {
    const CLASS: InformationClass = InformationClass::V2;
}

/// A ticket lies in a space and has at least the space's class; zone N
/// holds only V1 and V2 spaces, so its tickets are intranet data [D], as
/// the chat's messages. A V3 space's tickets exist only in zone V3.
impl Classified for Ticket {
    const CLASS: InformationClass = InformationClass::V2;
}

/// An entry has its ticket's class.
impl Classified for TicketEntry {
    const CLASS: InformationClass = InformationClass::V2;
}

/// A text block is the team's prepared wording in a space of zone N:
/// intranet data, as the space's tickets (#50).
impl Classified for TicketTextBlock {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use ulb_core::{Definition, InformationClass, Zone};

    use super::{Ticket, TicketDesk, TicketEntry, TicketTextBlock};

    #[test]
    fn ticket_rows_are_intranet_rows_of_zone_n() {
        assert_eq!(
            Definition::of::<TicketDesk>("ticket_desks").check(Zone::N),
            Ok(InformationClass::V2)
        );
        assert_eq!(
            Definition::of::<Ticket>("tickets").check(Zone::N),
            Ok(InformationClass::V2)
        );
        assert_eq!(
            Definition::of::<TicketEntry>("ticket_entries").check(Zone::N),
            Ok(InformationClass::V2)
        );
        assert_eq!(
            Definition::of::<TicketTextBlock>("ticket_text_blocks").check(Zone::N),
            Ok(InformationClass::V2)
        );
    }
}

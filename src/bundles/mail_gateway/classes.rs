//! Information class of the gateway's rows (SEC-01, `okf/architecture/zones.md`).

use ulb_core::{Classified, InformationClass};

use super::{MailAppointment, MailAttachment, MailMessage, MailboxState};

/// A requester's mail holds personal data and what they ask for: intranet
/// data [D]. Mail with V3 content does not belong in a function mailbox of
/// zone N; the gateway runs in zone N only.
impl Classified for MailMessage {
    const CLASS: InformationClass = InformationClass::V2;
}

/// Attachments go with their mail.
impl Classified for MailAttachment {
    const CLASS: InformationClass = InformationClass::V2;
}

/// A mailbox address and a time: internal.
impl Classified for MailboxState {
    const CLASS: InformationClass = InformationClass::V2;
}

/// An appointment names staff, times and a room: internal [V]. A
/// calendar entry with V3 content does not go to Exchange in zone N.
impl Classified for MailAppointment {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use ulb_core::{Definition, InformationClass, Zone};

    use super::{MailAppointment, MailAttachment, MailMessage, MailboxState};

    #[test]
    fn mail_rows_are_intranet_rows_of_zone_n() {
        for definition in [
            Definition::of::<MailMessage>("mail_gateway_messages"),
            Definition::of::<MailAttachment>("mail_gateway_attachments"),
            Definition::of::<MailboxState>("mail_gateway_mailboxes"),
            Definition::of::<MailAppointment>("mail_gateway_appointments"),
        ] {
            assert_eq!(definition.check(Zone::N), Ok(InformationClass::V2));
        }
    }
}

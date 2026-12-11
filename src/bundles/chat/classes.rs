//! Information class of the chat's rows (SEC-01, `okf/architecture/zones.md`).

use ulb_core::{Classified, InformationClass};

use super::{ChatMention, ChatMessage};

/// A message lies in a space and has at least the space's class; zone N
/// holds only V1 and V2 spaces, so its messages are intranet data [D]. A
/// V3 space's messages exist only in the database of zone V3.
impl Classified for ChatMessage {
    const CLASS: InformationClass = InformationClass::V2;
}

/// A mention belongs to a message and has its class.
impl Classified for ChatMention {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use ulb_core::{Definition, InformationClass, Zone};

    use super::{ChatMention, ChatMessage};

    #[test]
    fn chat_messages_are_intranet_rows_of_zone_n() {
        let definition = Definition::of::<ChatMessage>("chat_messages");
        assert_eq!(definition.check(Zone::N), Ok(InformationClass::V2));
        let definition = Definition::of::<ChatMention>("chat_mentions");
        assert_eq!(definition.check(Zone::N), Ok(InformationClass::V2));
    }
}

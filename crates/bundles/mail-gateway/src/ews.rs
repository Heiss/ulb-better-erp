//! The EWS codec of the Exchange port (open point Q7: EWS adapter first):
//! the SOAP requests the platform sends and the reading of Exchange's
//! answers. The glue posts them over HTTPS; this module does no I/O.
//!
//! The platform only reads a function mailbox: it asks for the mails
//! received in the inbox since its watermark ([`find_since`]) and fetches
//! their MIME source ([`get_mime`]). It never marks, moves or deletes, so
//! staff who work in the same mailbox in Outlook see it unchanged, and a
//! mail someone already read is still taken.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use roxmltree::{Document, Node};

/// Namespace of EWS messages.
pub const NS_MESSAGES: &str = "http://schemas.microsoft.com/exchange/services/2006/messages";
/// Namespace of EWS types.
pub const NS_TYPES: &str = "http://schemas.microsoft.com/exchange/services/2006/types";
/// Namespace of SOAP 1.1 envelopes.
pub const NS_SOAP: &str = "http://schemas.xmlsoap.org/soap/envelope/";
/// The schema version the requests ask for (Exchange 2016 and later,
/// on premises [E] 2026-12-08).
pub const VERSION: &str = "Exchange2016";
/// Most items one search returns; the next poll continues after them.
pub const PAGE: usize = 50;
/// Most items one `GetItem` fetches.
pub const FETCH: usize = 10;

/// An error answer of Exchange, or an answer that cannot be read.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("EWS {code}: {message}")]
pub struct EwsError {
    /// The `ResponseCode`, the SOAP fault code, or `Invalid` for an
    /// answer that is no EWS answer.
    pub code: String,
    pub message: String,
}

impl EwsError {
    pub(crate) fn invalid(message: impl Into<String>) -> Self {
        Self {
            code: "Invalid".to_owned(),
            message: message.into(),
        }
    }

    /// Whether a later attempt may succeed (a busy or restarting server).
    #[must_use]
    pub fn is_temporary(&self) -> bool {
        matches!(
            self.code.as_str(),
            "ErrorServerBusy"
                | "ErrorTimeoutExpired"
                | "ErrorInternalServerTransientError"
                | "ErrorMailboxMoveInProgress"
                | "ErrorMailboxStoreUnavailable"
                | "ErrorConnectionFailed"
        )
    }
}

/// An item found in the inbox.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// The EWS item ID.
    pub id: String,
    /// `DateTimeReceived`, `YYYY-MM-DDTHH:MM:SSZ`.
    pub received: String,
}

/// Whether `text` is a UTC time as EWS writes it: `YYYY-MM-DDTHH:MM:SSZ`.
/// Times of that form sort as text in time order (the watermark).
#[must_use]
pub fn is_utc_time(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 20
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            10 => *byte == b'T',
            13 | 16 => *byte == b':',
            19 => *byte == b'Z',
            _ => byte.is_ascii_digit(),
        })
}

/// `text` escaped for XML content and attribute values.
#[must_use]
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if c.is_control() && !matches!(c, '\t' | '\n' | '\r') => {}
            c => out.push(c),
        }
    }
    out
}

pub(crate) fn envelope(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
         <soap:Envelope xmlns:soap=\"{NS_SOAP}\" xmlns:t=\"{NS_TYPES}\" xmlns:m=\"{NS_MESSAGES}\">\
         <soap:Header><t:RequestServerVersion Version=\"{VERSION}\"/></soap:Header>\
         <soap:Body>{body}</soap:Body></soap:Envelope>"
    )
}

/// `FindItem`: up to [`PAGE`] items of the inbox of `mailbox` received at
/// or after `since` (a [`is_utc_time`] value), oldest first, with their
/// receive time. "At or after", because several mails can share a second;
/// the store drops the ones it has by their message ID.
#[must_use]
pub fn find_since(mailbox: &str, since: &str) -> String {
    envelope(&format!(
        "<m:FindItem Traversal=\"Shallow\">\
         <m:ItemShape><t:BaseShape>IdOnly</t:BaseShape>\
         <t:AdditionalProperties><t:FieldURI FieldURI=\"item:DateTimeReceived\"/></t:AdditionalProperties>\
         </m:ItemShape>\
         <m:IndexedPageItemView MaxEntriesReturned=\"{PAGE}\" Offset=\"0\" BasePoint=\"Beginning\"/>\
         <m:Restriction><t:IsGreaterThanOrEqualTo><t:FieldURI FieldURI=\"item:DateTimeReceived\"/>\
         <t:FieldURIOrConstant><t:Constant Value=\"{since}\"/></t:FieldURIOrConstant>\
         </t:IsGreaterThanOrEqualTo></m:Restriction>\
         <m:SortOrder><t:FieldOrder Order=\"Ascending\"><t:FieldURI FieldURI=\"item:DateTimeReceived\"/>\
         </t:FieldOrder></m:SortOrder>\
         <m:ParentFolderIds><t:DistinguishedFolderId Id=\"inbox\"><t:Mailbox>\
         <t:EmailAddress>{mailbox}</t:EmailAddress></t:Mailbox></t:DistinguishedFolderId></m:ParentFolderIds>\
         </m:FindItem>",
        since = escape(since),
        mailbox = escape(mailbox),
    ))
}

/// `GetItem`: the MIME source of the items `ids` (at most [`FETCH`]).
#[must_use]
pub fn get_mime(ids: &[String]) -> String {
    let items = ids.iter().fold(String::new(), |mut out, id| {
        out.push_str("<t:ItemId Id=\"");
        out.push_str(&escape(id));
        out.push_str("\"/>");
        out
    });
    envelope(&format!(
        "<m:GetItem><m:ItemShape><t:BaseShape>IdOnly</t:BaseShape>\
         <t:IncludeMimeContent>true</t:IncludeMimeContent></m:ItemShape>\
         <m:ItemIds>{items}</m:ItemIds></m:GetItem>"
    ))
}

pub(crate) fn child<'a, 'i>(node: Node<'a, 'i>, ns: &str, name: &str) -> Option<Node<'a, 'i>> {
    node.children().find(|n| n.has_tag_name((ns, name)))
}

pub(crate) fn descendants<'a, 'i>(
    node: Node<'a, 'i>,
    ns: &'a str,
    name: &'a str,
) -> impl Iterator<Item = Node<'a, 'i>> {
    node.descendants().filter(move |n| n.has_tag_name((ns, name)))
}

/// The SOAP body of an answer, or the fault it carries.
pub(crate) fn body<'a, 'i>(doc: &'a Document<'i>) -> Result<Node<'a, 'i>, EwsError> {
    let root = doc.root_element();
    if !root.has_tag_name((NS_SOAP, "Envelope")) {
        return Err(EwsError::invalid("the answer is no SOAP envelope"));
    }
    let body = child(root, NS_SOAP, "Body").ok_or_else(|| EwsError::invalid("the answer has no SOAP body"))?;
    if let Some(fault) = child(body, NS_SOAP, "Fault") {
        let text = |name: &str| {
            fault
                .children()
                .find(|n| n.tag_name().name() == name)
                .and_then(|n| n.text())
                .unwrap_or_default()
                .trim()
                .to_owned()
        };
        let detail = descendants(fault, NS_TYPES, "ResponseCode")
            .next()
            .and_then(|n| n.text());
        return Err(EwsError {
            code: detail.map_or_else(|| text("faultcode"), str::to_owned),
            message: text("faultstring"),
        });
    }
    Ok(body)
}

/// The error of one response message, `None` when it succeeded.
pub(crate) fn response_error(message: Node<'_, '_>) -> Option<EwsError> {
    if message.attribute("ResponseClass") == Some("Success") {
        return None;
    }
    let text = |name: &str| {
        child(message, NS_MESSAGES, name)
            .and_then(|n| n.text())
            .unwrap_or_default()
            .trim()
            .to_owned()
    };
    Some(EwsError {
        code: text("ResponseCode"),
        message: text("MessageText"),
    })
}

pub(crate) fn parse_doc(xml: &str) -> Result<Document<'_>, EwsError> {
    Document::parse(xml).map_err(|error| EwsError::invalid(format!("the answer is no XML: {error}")))
}

/// Reads the answer to [`find_since`]: the items, oldest first.
///
/// # Errors
///
/// The [`EwsError`] of a fault, an error response or an unreadable answer.
pub fn read_find(xml: &str) -> Result<Vec<Found>, EwsError> {
    let doc = parse_doc(xml)?;
    let body = body(&doc)?;
    let message = descendants(body, NS_MESSAGES, "FindItemResponseMessage")
        .next()
        .ok_or_else(|| EwsError::invalid("the answer has no FindItemResponseMessage"))?;
    if let Some(error) = response_error(message) {
        return Err(error);
    }
    let mut found = Vec::new();
    for item in descendants(message, NS_TYPES, "ItemId") {
        let id = item.attribute("Id").filter(|id| !id.is_empty());
        let received = item
            .parent()
            .and_then(|parent| child(parent, NS_TYPES, "DateTimeReceived"))
            .and_then(|n| n.text())
            .map(str::trim)
            .filter(|time| is_utc_time(time));
        match (id, received) {
            (Some(id), Some(received)) => found.push(Found {
                id: id.to_owned(),
                received: received.to_owned(),
            }),
            _ => return Err(EwsError::invalid("an item lacks its ID or receive time")),
        }
    }
    Ok(found)
}

/// One fetched item: its ID and its MIME source, or the error Exchange
/// answered for this item alone.
pub type Fetched = (String, Result<Vec<u8>, EwsError>);

/// Reads the answer to [`get_mime`], one entry per response message.
///
/// # Errors
///
/// The [`EwsError`] of a fault or an unreadable answer.
pub fn read_mime(xml: &str) -> Result<Vec<Fetched>, EwsError> {
    let doc = parse_doc(xml)?;
    let body = body(&doc)?;
    let mut fetched = Vec::new();
    for message in descendants(body, NS_MESSAGES, "GetItemResponseMessage") {
        let id = descendants(message, NS_TYPES, "ItemId")
            .next()
            .and_then(|n| n.attribute("Id"))
            .unwrap_or_default()
            .to_owned();
        if let Some(error) = response_error(message) {
            fetched.push((id, Err(error)));
            continue;
        }
        let mime = descendants(message, NS_TYPES, "MimeContent")
            .next()
            .and_then(|n| n.text())
            .ok_or_else(|| EwsError::invalid("an item has no MimeContent"))
            .and_then(|text| {
                let compact: String = text.chars().filter(|c| !c.is_ascii_whitespace()).collect();
                STANDARD
                    .decode(compact)
                    .map_err(|error| EwsError::invalid(format!("MimeContent is not base64: {error}")))
            });
        fetched.push((id, mime));
    }
    Ok(fetched)
}

/// The fetched entry of each requested ID, in the order of `ids`; `None`
/// where Exchange sent no entry that surely belongs to the ID (the next
/// poll asks again).
///
/// EWS answers one response message per requested ID, in request order,
/// and an error message often carries no ID. So entries are paired by
/// position only when their number matches and every entry that names an
/// ID names the requested one. Otherwise they are paired by ID alone, so a
/// missing, extra or reordered entry never gives one mail the result of
/// another (which could skip a mail or store it under the wrong item).
#[must_use]
pub fn pair_fetched(ids: &[String], fetched: Vec<Fetched>) -> Vec<Option<Result<Vec<u8>, EwsError>>> {
    let in_order = fetched.len() == ids.len()
        && fetched
            .iter()
            .zip(ids)
            .all(|((id, _), wanted)| id.is_empty() || id == wanted);
    if in_order {
        return fetched.into_iter().map(|(_, result)| Some(result)).collect();
    }
    let mut by_id: Vec<Option<Fetched>> = fetched.into_iter().filter(|(id, _)| !id.is_empty()).map(Some).collect();
    ids.iter()
        .map(|wanted| {
            by_id
                .iter_mut()
                .find(|entry| entry.as_ref().is_some_and(|(id, _)| id == wanted))
                .and_then(Option::take)
                .map(|(_, result)| result)
        })
        .collect()
}

/// What became of one found item in a poll.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taken {
    /// Stored (or stored before) and handed over.
    Yes,
    /// Refused for good (not a mail, too large, deleted meanwhile); logged.
    Refused,
    /// Failed for now (a busy server); the next poll takes it again.
    Later,
}

/// The watermark after a poll: the receive time of the last item before
/// the first one that failed for now, never earlier than `old`. Items are
/// in the order of [`read_find`] (oldest first), so no mail is skipped: a
/// mail that fails for now holds the watermark, and the ones after it come
/// again and are dropped by their message ID.
#[must_use]
pub fn next_watermark(old: &str, items: &[(&Found, Taken)]) -> String {
    let mut mark = old;
    for (found, taken) in items {
        if *taken == Taken::Later {
            break;
        }
        if found.received.as_str() > mark {
            mark = &found.received;
        }
    }
    mark.to_owned()
}

#[cfg(test)]
#[path = "ews_tests.rs"]
mod tests;

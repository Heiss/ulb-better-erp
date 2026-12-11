//! Calendar entries through Exchange (#42, SVC-05, open point Q7): the
//! platform keeps its own appointments and writes each one into the
//! calendar of a function account through the EWS adapter. Exchange is a
//! copy for Outlook users, never a source: the platform reads no calendar,
//! so the platform calendar shows only platform appointments.
//!
//! Every appointment carries its platform key as an extended property of
//! the item ([`PROPERTY_SET`], [`PROPERTY_NAME`]). When a create went
//! through but its answer was lost, the next attempt finds the item by
//! that key ([`find_by_key`]) instead of creating it twice. The search is
//! always restricted to one key; it never lists the calendar.
//!
//! Changes overwrite the item (`AlwaysOverwrite`: the platform wins over an
//! edit in Outlook) and tell the attendees; a cancellation deletes the item
//! and sends them the cancellation.

use roxmltree::Node;
use serde::{Deserialize, Serialize};
use ulb_core::outbox::Outcome;

use crate::address::Address;
use crate::ews::{
    EwsError, NS_MESSAGES, NS_TYPES, body, descendants, envelope, escape, is_utc_time, parse_doc, response_error,
};

/// Most bytes of an appointment key.
pub const KEY_MAX: usize = 120;
/// Most attendees of one appointment (mass invitations).
pub const ATTENDEES_MAX: usize = 50;
/// Most characters of a subject or a location.
pub const LINE_MAX: usize = 255;
/// Most bytes of the text.
pub const TEXT_MAX: usize = 64 * 1024;
/// The property set of the platform's extended property (a fixed GUID of
/// this platform).
pub const PROPERTY_SET: &str = "0e738c38-0068-4b7f-9428-2395f8b308cf";
/// The name of the extended property that holds the platform key.
pub const PROPERTY_NAME: &str = "ulb-appointment-key";
/// The answer code of an item that is gone (deleted in Outlook).
pub const ITEM_NOT_FOUND: &str = "ErrorItemNotFound";

/// An appointment as the platform plans it. Times are UTC in the EWS form
/// `YYYY-MM-DDTHH:MM:SSZ`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Appointment {
    pub subject: String,
    /// Plain text.
    pub text: String,
    pub start: String,
    pub end: String,
    pub location: Option<String>,
    /// Who gets the invitation; empty for an entry in the function
    /// account's calendar only.
    pub attendees: Vec<Address>,
}

/// Why an appointment or a key is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CalendarError {
    #[error("the appointment key must be 1 to {KEY_MAX} of a-z, 0-9, `.`, `_`, `:`, `-`")]
    Key,
    #[error("the subject must be 1 to {LINE_MAX} characters without control characters")]
    Subject,
    #[error("the location must be 1 to {LINE_MAX} characters without control characters")]
    Location,
    #[error("the text must be at most {TEXT_MAX} bytes without NUL")]
    Text,
    #[error("start and end must be UTC times like 2026-12-10T09:00:00Z")]
    Time,
    #[error("the end must be after the start")]
    Order,
    #[error("at most {ATTENDEES_MAX} attendees")]
    TooManyAttendees,
}

/// Checks an appointment key: it names the appointment for good and goes
/// into outbox keys and Exchange.
///
/// # Errors
///
/// [`CalendarError::Key`].
pub fn check_key(key: &str) -> Result<(), CalendarError> {
    let fine = !key.is_empty()
        && key.len() <= KEY_MAX
        && key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '.' | '_' | ':' | '-'));
    if fine { Ok(()) } else { Err(CalendarError::Key) }
}

fn is_line(text: &str) -> bool {
    let count = text.chars().count();
    (1..=LINE_MAX).contains(&count) && !text.chars().any(char::is_control) && !text.trim().is_empty()
}

impl Appointment {
    /// Checks the appointment before it is stored.
    ///
    /// # Errors
    ///
    /// The first [`CalendarError`] found.
    pub fn check(&self) -> Result<(), CalendarError> {
        if !is_line(&self.subject) {
            return Err(CalendarError::Subject);
        }
        if self.location.as_deref().is_some_and(|location| !is_line(location)) {
            return Err(CalendarError::Location);
        }
        if self.text.len() > TEXT_MAX || self.text.contains('\0') {
            return Err(CalendarError::Text);
        }
        if !is_utc_time(&self.start) || !is_utc_time(&self.end) {
            return Err(CalendarError::Time);
        }
        // The EWS form sorts as text in time order.
        if self.end <= self.start {
            return Err(CalendarError::Order);
        }
        if self.attendees.len() > ATTENDEES_MAX {
            return Err(CalendarError::TooManyAttendees);
        }
        Ok(())
    }
}

fn key_property() -> String {
    format!(
        "<t:ExtendedFieldURI PropertySetId=\"{PROPERTY_SET}\" PropertyName=\"{PROPERTY_NAME}\" PropertyType=\"String\"/>"
    )
}

fn calendar_of(mailbox: &str) -> String {
    format!(
        "<t:DistinguishedFolderId Id=\"calendar\"><t:Mailbox><t:EmailAddress>{}</t:EmailAddress></t:Mailbox>\
         </t:DistinguishedFolderId>",
        escape(mailbox)
    )
}

fn attendees(list: &[Address]) -> String {
    list.iter().fold(String::new(), |mut out, address| {
        out.push_str("<t:Attendee><t:Mailbox><t:EmailAddress>");
        out.push_str(&escape(address.as_str()));
        out.push_str("</t:EmailAddress></t:Mailbox></t:Attendee>");
        out
    })
}

/// `FindItem`: the item in the calendar of `mailbox` that carries the
/// platform key `key`, if any. Restricted to that key; it lists nothing
/// else.
#[must_use]
pub fn find_by_key(mailbox: &str, key: &str) -> String {
    envelope(&format!(
        "<m:FindItem Traversal=\"Shallow\">\
         <m:ItemShape><t:BaseShape>IdOnly</t:BaseShape></m:ItemShape>\
         <m:IndexedPageItemView MaxEntriesReturned=\"1\" Offset=\"0\" BasePoint=\"Beginning\"/>\
         <m:Restriction><t:IsEqualTo>{property}\
         <t:FieldURIOrConstant><t:Constant Value=\"{key}\"/></t:FieldURIOrConstant></t:IsEqualTo></m:Restriction>\
         <m:ParentFolderIds>{folder}</m:ParentFolderIds></m:FindItem>",
        property = key_property(),
        key = escape(key),
        folder = calendar_of(mailbox),
    ))
}

/// `CreateItem`: the appointment in the calendar of `mailbox` with the
/// platform key; invitations go to the attendees.
#[must_use]
pub fn create(mailbox: &str, key: &str, appointment: &Appointment) -> String {
    let location = appointment
        .location
        .as_deref()
        .map(|location| format!("<t:Location>{}</t:Location>", escape(location)))
        .unwrap_or_default();
    let attendees = if appointment.attendees.is_empty() {
        String::new()
    } else {
        format!(
            "<t:RequiredAttendees>{}</t:RequiredAttendees>",
            attendees(&appointment.attendees)
        )
    };
    envelope(&format!(
        "<m:CreateItem SendMeetingInvitations=\"SendToAllAndSaveCopy\">\
         <m:SavedItemFolderId>{folder}</m:SavedItemFolderId><m:Items><t:CalendarItem>\
         <t:Subject>{subject}</t:Subject><t:Body BodyType=\"Text\">{text}</t:Body>\
         <t:ExtendedProperty>{property}<t:Value>{key}</t:Value></t:ExtendedProperty>\
         <t:Start>{start}</t:Start><t:End>{end}</t:End>{location}{attendees}\
         </t:CalendarItem></m:Items></m:CreateItem>",
        folder = calendar_of(mailbox),
        subject = escape(&appointment.subject),
        text = escape(&appointment.text),
        property = key_property(),
        key = escape(key),
        start = escape(&appointment.start),
        end = escape(&appointment.end),
    ))
}

fn set(field: &str, element: &str, value: &str) -> String {
    format!(
        "<t:SetItemField><t:FieldURI FieldURI=\"{field}\"/><t:CalendarItem>{}</t:CalendarItem></t:SetItemField>",
        element.replace("{}", value)
    )
}

fn delete_field(field: &str) -> String {
    format!("<t:DeleteItemField><t:FieldURI FieldURI=\"{field}\"/></t:DeleteItemField>")
}

/// `UpdateItem`: every field of the item `item_id` set to `appointment`,
/// overwriting edits made in Outlook; the attendees get the update.
#[must_use]
pub fn update(item_id: &str, appointment: &Appointment) -> String {
    let mut updates = [
        set(
            "item:Subject",
            "<t:Subject>{}</t:Subject>",
            &escape(&appointment.subject),
        ),
        set(
            "item:Body",
            "<t:Body BodyType=\"Text\">{}</t:Body>",
            &escape(&appointment.text),
        ),
        set("calendar:Start", "<t:Start>{}</t:Start>", &escape(&appointment.start)),
        set("calendar:End", "<t:End>{}</t:End>", &escape(&appointment.end)),
    ]
    .concat();
    updates.push_str(&match &appointment.location {
        Some(location) => set("calendar:Location", "<t:Location>{}</t:Location>", &escape(location)),
        None => delete_field("calendar:Location"),
    });
    updates.push_str(&if appointment.attendees.is_empty() {
        delete_field("calendar:RequiredAttendees")
    } else {
        set(
            "calendar:RequiredAttendees",
            "<t:RequiredAttendees>{}</t:RequiredAttendees>",
            &attendees(&appointment.attendees),
        )
    });
    envelope(&format!(
        "<m:UpdateItem ConflictResolution=\"AlwaysOverwrite\" \
         SendMeetingInvitationsOrCancellations=\"SendToAllAndSaveCopy\">\
         <m:ItemChanges><t:ItemChange><t:ItemId Id=\"{id}\"/><t:Updates>{updates}</t:Updates></t:ItemChange>\
         </m:ItemChanges></m:UpdateItem>",
        id = escape(item_id),
    ))
}

/// `DeleteItem`: removes the item `item_id` and sends the attendees the
/// cancellation.
#[must_use]
pub fn delete(item_id: &str) -> String {
    envelope(&format!(
        "<m:DeleteItem DeleteType=\"MoveToDeletedItems\" SendMeetingCancellations=\"SendToAllAndSaveCopy\">\
         <m:ItemIds><t:ItemId Id=\"{}\"/></m:ItemIds></m:DeleteItem>",
        escape(item_id)
    ))
}

/// The one response message named `name`, checked for success.
fn message<'a, 'i>(root: Node<'a, 'i>, name: &'static str) -> Result<Node<'a, 'i>, EwsError> {
    let message = descendants(root, NS_MESSAGES, name)
        .next()
        .ok_or_else(|| EwsError::invalid(format!("the answer has no {name}")))?;
    response_error(message).map_or(Ok(message), Err)
}

fn first_item_id(node: Node<'_, '_>) -> Option<String> {
    descendants(node, NS_TYPES, "ItemId")
        .next()
        .and_then(|item| item.attribute("Id"))
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}

/// Reads the answer to [`find_by_key`]: the item's ID, `None` if there is
/// no item with the key.
///
/// # Errors
///
/// The [`EwsError`] of a fault, an error response or an unreadable answer.
pub fn read_find(xml: &str) -> Result<Option<String>, EwsError> {
    let doc = parse_doc(xml)?;
    let message = message(body(&doc)?, "FindItemResponseMessage")?;
    Ok(first_item_id(message))
}

/// Reads the answer to [`create`]: the new item's ID.
///
/// # Errors
///
/// As [`read_find`]; also when the answer names no item.
pub fn read_create(xml: &str) -> Result<String, EwsError> {
    let doc = parse_doc(xml)?;
    let message = message(body(&doc)?, "CreateItemResponseMessage")?;
    first_item_id(message).ok_or_else(|| EwsError::invalid("the created item has no ID"))
}

/// Reads the answer to [`update`].
///
/// # Errors
///
/// As [`read_find`]; [`ITEM_NOT_FOUND`] when the item is gone.
pub fn read_update(xml: &str) -> Result<(), EwsError> {
    let doc = parse_doc(xml)?;
    message(body(&doc)?, "UpdateItemResponseMessage").map(|_| ())
}

/// Reads the answer to [`delete`].
///
/// # Errors
///
/// As [`read_update`].
pub fn read_delete(xml: &str) -> Result<(), EwsError> {
    let doc = parse_doc(xml)?;
    message(body(&doc)?, "DeleteItemResponseMessage").map(|_| ())
}

/// The next request for an appointment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Look for an item with the key (the ID is not known).
    Find,
    Create,
    /// Overwrite the item with this ID.
    Update(String),
    /// Delete the item with this ID.
    Delete(String),
    /// Exchange is in step.
    Done,
}

/// The first step for an appointment whose item ID is `item` (`None`
/// when no create was confirmed yet).
#[must_use]
pub fn first_step(cancelled: bool, item: Option<&str>) -> Step {
    match (cancelled, item) {
        (false, Some(id)) => Step::Update(id.to_owned()),
        (true, Some(id)) => Step::Delete(id.to_owned()),
        (_, None) => Step::Find,
    }
}

/// The step after the search by key found `found`.
#[must_use]
pub fn after_find(cancelled: bool, found: Option<String>) -> Step {
    match (cancelled, found) {
        (false, Some(id)) => Step::Update(id),
        (true, Some(id)) => Step::Delete(id),
        (false, None) => Step::Create,
        (true, None) => Step::Done,
    }
}

/// The step after Exchange answered that the item is gone (deleted in
/// Outlook): the platform's appointment comes back, a cancelled one is
/// done.
#[must_use]
pub fn after_missing(cancelled: bool) -> Step {
    if cancelled { Step::Done } else { Step::Create }
}

/// The outbox outcome of an EWS error: a temporary error, a lost
/// connection or an HTTP error (a wrong login the operator fixes) is tried
/// again; an error answer for the request itself fails it for the operator.
#[must_use]
pub fn after_error(error: &EwsError) -> Outcome {
    if error.is_temporary() || error.code.starts_with("HTTP ") {
        Outcome::Retry(error.to_string())
    } else {
        Outcome::Reject(error.to_string())
    }
}

#[cfg(test)]
#[path = "calendar_tests.rs"]
mod tests;

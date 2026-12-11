use roxmltree::Document;

use super::*;
use crate::ews::NS_SOAP;

fn appointment() -> Appointment {
    Appointment {
        subject: "Sprint-Review".to_owned(),
        text: "Bitte <Demo> & Fragen mitbringen.".to_owned(),
        start: "2026-12-14T09:00:00Z".to_owned(),
        end: "2026-12-14T10:00:00Z".to_owned(),
        location: Some("Raum 1.04".to_owned()),
        attendees: vec![
            Address::parse("max@ulb.example").unwrap(),
            Address::parse("erika@ulb.example").unwrap(),
        ],
    }
}

fn answer(body: &str) -> String {
    format!(
        "<s:Envelope xmlns:s=\"{NS_SOAP}\"><s:Body xmlns:m=\"{NS_MESSAGES}\" xmlns:t=\"{NS_TYPES}\">{body}</s:Body>\
         </s:Envelope>"
    )
}

fn response(name: &str, class: &str, code: &str, inner: &str) -> String {
    answer(&format!(
        "<m:{name}Response><m:ResponseMessages><m:{name}ResponseMessage ResponseClass=\"{class}\">\
         <m:MessageText>text</m:MessageText><m:ResponseCode>{code}</m:ResponseCode>{inner}\
         </m:{name}ResponseMessage></m:ResponseMessages></m:{name}Response>"
    ))
}

/// Text of every EWS type element named `name` in `xml`, in document order.
fn texts(xml: &str, name: &str) -> Vec<String> {
    let doc = Document::parse(xml).unwrap();
    doc.descendants()
        .filter(|node| node.has_tag_name((NS_TYPES, name)))
        .map(|node| node.text().unwrap_or_default().to_owned())
        .collect()
}

#[test]
fn keys_are_short_lower_case_names() {
    for good in ["cadences:meeting:12", "a", "x.y_z-1", &"k".repeat(KEY_MAX)] {
        assert_eq!(check_key(good), Ok(()), "{good}");
    }
    for bad in ["", "Großes", "a b", "a/b", "a\"b", "a\nb", &"k".repeat(KEY_MAX + 1)] {
        assert_eq!(check_key(bad), Err(CalendarError::Key), "{bad}");
    }
}

type Change = fn(&mut Appointment);

#[test]
fn an_appointment_is_checked_field_by_field() {
    assert_eq!(appointment().check(), Ok(()));
    let cases: [(Change, CalendarError); 10] = [
        (|a| a.subject = String::new(), CalendarError::Subject),
        (|a| a.subject = "   ".to_owned(), CalendarError::Subject),
        (|a| a.subject = "a\u{1b}b".to_owned(), CalendarError::Subject),
        (|a| a.subject = "s".repeat(LINE_MAX + 1), CalendarError::Subject),
        (|a| a.location = Some("x\ny".to_owned()), CalendarError::Location),
        (|a| a.text = "a\0b".to_owned(), CalendarError::Text),
        (|a| a.text = "t".repeat(TEXT_MAX + 1), CalendarError::Text),
        (|a| a.start = "2026-12-14 09:00".to_owned(), CalendarError::Time),
        (|a| a.end = a.start.clone(), CalendarError::Order),
        (
            |a| a.attendees = vec![Address::parse("x@ulb.example").unwrap(); ATTENDEES_MAX + 1],
            CalendarError::TooManyAttendees,
        ),
    ];
    for (change, error) in cases {
        let mut bad = appointment();
        change(&mut bad);
        assert_eq!(bad.check(), Err(error.clone()), "{error}");
    }
    let mut edge = appointment();
    edge.subject = "s".repeat(LINE_MAX);
    edge.text = "t".repeat(TEXT_MAX);
    edge.location = None;
    edge.attendees = vec![Address::parse("x@ulb.example").unwrap(); ATTENDEES_MAX];
    assert_eq!(edge.check(), Ok(()));
}

#[test]
fn the_search_is_restricted_to_one_key_in_the_function_calendar() {
    let xml = find_by_key("termine@ulb.example", "meeting:\"1\"");
    let doc = Document::parse(&xml).unwrap();
    let restriction = doc
        .descendants()
        .find(|node| node.has_tag_name((NS_MESSAGES, "Restriction")))
        .expect("every search is restricted");
    let property = restriction
        .descendants()
        .find(|node| node.has_tag_name((NS_TYPES, "ExtendedFieldURI")))
        .unwrap();
    assert_eq!(property.attribute("PropertySetId"), Some(PROPERTY_SET));
    assert_eq!(property.attribute("PropertyName"), Some(PROPERTY_NAME));
    let constant = restriction
        .descendants()
        .find(|node| node.has_tag_name((NS_TYPES, "Constant")))
        .unwrap();
    assert_eq!(constant.attribute("Value"), Some("meeting:\"1\""));
    assert_eq!(texts(&xml, "EmailAddress"), ["termine@ulb.example"]);
    let folder = doc
        .descendants()
        .find(|node| node.has_tag_name((NS_TYPES, "DistinguishedFolderId")))
        .unwrap();
    assert_eq!(folder.attribute("Id"), Some("calendar"));
}

/// The platform never lists a calendar: no request of this module asks
/// for a calendar view or an unrestricted search.
#[test]
fn no_request_reads_the_calendar_beyond_one_key() {
    let a = appointment();
    for xml in [
        find_by_key("termine@ulb.example", "k"),
        create("termine@ulb.example", "k", &a),
        update("ID", &a),
        delete("ID"),
    ] {
        assert!(!xml.contains("CalendarView"), "{xml}");
        assert!(!xml.contains("GetItem"), "{xml}");
        if xml.contains("FindItem") {
            assert!(xml.contains("<m:Restriction><t:IsEqualTo><t:ExtendedFieldURI"), "{xml}");
            assert!(xml.contains("MaxEntriesReturned=\"1\""), "{xml}");
        }
    }
}

#[test]
fn a_create_carries_the_key_the_times_and_the_attendees_escaped() {
    let xml = create("termine@ulb.example", "meeting:1", &appointment());
    assert!(xml.contains("SendMeetingInvitations=\"SendToAllAndSaveCopy\""));
    let expected: [(&str, &[&str]); 8] = [
        ("Subject", &["Sprint-Review"]),
        ("Body", &["Bitte <Demo> & Fragen mitbringen."]),
        ("Value", &["meeting:1"]),
        ("Start", &["2026-12-14T09:00:00Z"]),
        ("End", &["2026-12-14T10:00:00Z"]),
        ("Location", &["Raum 1.04"]),
        (
            "EmailAddress",
            &["termine@ulb.example", "max@ulb.example", "erika@ulb.example"],
        ),
        ("ItemId", &[]),
    ];
    for (name, values) in expected {
        assert_eq!(texts(&xml, name), values, "{name}");
    }
}

/// EWS checks the order of the item's elements against its schema.
#[test]
fn a_create_keeps_the_schema_order_and_leaves_out_empty_fields() {
    let order = |xml: &str| -> Vec<String> {
        let doc = Document::parse(xml).unwrap();
        let item = doc
            .descendants()
            .find(|node| node.has_tag_name((NS_TYPES, "CalendarItem")))
            .unwrap();
        item.children().map(|node| node.tag_name().name().to_owned()).collect()
    };
    assert_eq!(
        order(&create("termine@ulb.example", "k", &appointment())),
        [
            "Subject",
            "Body",
            "ExtendedProperty",
            "Start",
            "End",
            "Location",
            "RequiredAttendees"
        ]
    );
    let mut bare = appointment();
    bare.location = None;
    bare.attendees.clear();
    assert_eq!(
        order(&create("termine@ulb.example", "k", &bare)),
        ["Subject", "Body", "ExtendedProperty", "Start", "End"]
    );
}

#[test]
fn an_update_overwrites_every_field_and_clears_the_empty_ones() {
    let xml = update("ID\"1", &appointment());
    assert!(xml.contains("ConflictResolution=\"AlwaysOverwrite\""));
    assert!(xml.contains("SendMeetingInvitationsOrCancellations=\"SendToAllAndSaveCopy\""));
    assert!(xml.contains("<t:ItemId Id=\"ID&quot;1\"/>"));
    let doc = Document::parse(&xml).unwrap();
    let fields: Vec<&str> = doc
        .descendants()
        .filter(|node| node.has_tag_name((NS_TYPES, "FieldURI")))
        .filter_map(|node| node.attribute("FieldURI"))
        .collect();
    assert_eq!(
        fields,
        [
            "item:Subject",
            "item:Body",
            "calendar:Start",
            "calendar:End",
            "calendar:Location",
            "calendar:RequiredAttendees"
        ]
    );
    assert_eq!(texts(&xml, "Body"), ["Bitte <Demo> & Fragen mitbringen."]);
    let mut bare = appointment();
    bare.location = None;
    bare.attendees.clear();
    let xml = update("ID", &bare);
    assert_eq!(xml.matches("<t:DeleteItemField>").count(), 2, "{xml}");
    assert!(xml.contains("calendar:Location") && xml.contains("calendar:RequiredAttendees"));
}

#[test]
fn a_delete_sends_the_cancellation() {
    let xml = delete("ID-9");
    assert!(xml.contains("SendMeetingCancellations=\"SendToAllAndSaveCopy\""));
    assert!(xml.contains("<t:ItemId Id=\"ID-9\"/>"));
}

const ITEM: &str = "<m:Items><t:CalendarItem><t:ItemId Id=\"AAA\" ChangeKey=\"c\"/></t:CalendarItem></m:Items>";

#[test]
fn successful_answers_give_the_item() {
    let found =
        "<m:RootFolder><t:Items><t:CalendarItem><t:ItemId Id=\"AAA\"/></t:CalendarItem></t:Items></m:RootFolder>";
    assert_eq!(
        read_find(&response("FindItem", "Success", "NoError", found)),
        Ok(Some("AAA".to_owned()))
    );
    assert_eq!(
        read_find(&response(
            "FindItem",
            "Success",
            "NoError",
            "<m:RootFolder><t:Items/></m:RootFolder>"
        )),
        Ok(None)
    );
    assert_eq!(
        read_create(&response("CreateItem", "Success", "NoError", ITEM)),
        Ok("AAA".to_owned())
    );
    assert_eq!(read_update(&response("UpdateItem", "Success", "NoError", ITEM)), Ok(()));
    assert_eq!(read_delete(&response("DeleteItem", "Success", "NoError", "")), Ok(()));
}

#[test]
fn error_answers_and_non_answers_give_their_code() {
    let fault =
        answer("<s:Fault><faultcode>a:ErrorSchemaValidation</faultcode><faultstring>bad</faultstring></s:Fault>");
    let cases: [(Result<(), EwsError>, &str); 8] = [
        (
            read_update(&response("UpdateItem", "Error", ITEM_NOT_FOUND, "")),
            ITEM_NOT_FOUND,
        ),
        (
            read_delete(&response("DeleteItem", "Error", "ErrorAccessDenied", "")),
            "ErrorAccessDenied",
        ),
        (
            read_create(&response("CreateItem", "Error", "ErrorServerBusy", "")).map(|_| ()),
            "ErrorServerBusy",
        ),
        (
            read_create(&response("CreateItem", "Success", "NoError", "<m:Items/>")).map(|_| ()),
            "Invalid",
        ),
        // The answer to another request is no answer.
        (
            read_update(&response("DeleteItem", "Success", "NoError", "")),
            "Invalid",
        ),
        (read_find("no xml").map(|_| ()), "Invalid"),
        (read_create(&fault).map(|_| ()), "a:ErrorSchemaValidation"),
        (read_delete(&fault), "a:ErrorSchemaValidation"),
    ];
    for (result, code) in cases {
        assert_eq!(result.unwrap_err().code, code);
    }
    let gone = read_update(&response("UpdateItem", "Error", ITEM_NOT_FOUND, "")).unwrap_err();
    assert_eq!(gone.message, "text");
}

#[test]
fn the_steps_bring_exchange_in_step_with_the_platform() {
    let id = |text: &str| Some(text.to_owned());
    let cases = [
        (first_step(false, Some("A")), Step::Update("A".to_owned())),
        (first_step(true, Some("A")), Step::Delete("A".to_owned())),
        (first_step(false, None), Step::Find),
        (first_step(true, None), Step::Find),
        (after_find(false, id("B")), Step::Update("B".to_owned())),
        (after_find(true, id("B")), Step::Delete("B".to_owned())),
        (after_find(false, None), Step::Create),
        (after_find(true, None), Step::Done),
        (after_missing(false), Step::Create),
        (after_missing(true), Step::Done),
    ];
    for (index, (step, expected)) in cases.into_iter().enumerate() {
        assert_eq!(step, expected, "case {index}");
    }
}

#[test]
fn errors_retry_when_they_may_pass_and_fail_otherwise() {
    let error = |code: &str| EwsError {
        code: code.to_owned(),
        message: "m".to_owned(),
    };
    for code in ["ErrorServerBusy", "ErrorConnectionFailed", "HTTP 401", "HTTP 503"] {
        assert!(matches!(after_error(&error(code)), Outcome::Retry(_)), "{code}");
    }
    for code in ["ErrorAccessDenied", "Invalid", "ErrorSchemaValidation"] {
        assert_eq!(
            after_error(&error(code)),
            Outcome::Reject(format!("EWS {code}: m")),
            "{code}"
        );
    }
}

use super::*;

fn answer(body: &str) -> String {
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\
         <s:Envelope xmlns:s=\"{NS_SOAP}\"><s:Header/><s:Body \
         xmlns:m=\"{NS_MESSAGES}\" xmlns:t=\"{NS_TYPES}\">{body}</s:Body></s:Envelope>"
    )
}

#[test]
fn utc_times_have_exactly_the_ews_form() {
    assert!(is_utc_time("2026-12-10T06:11:02Z"));
    for bad in [
        "",
        "2026-12-10T06:11:02",
        "2026-12-10 06:11:02Z",
        "2026-12-10T06:11:02+01:00",
        "2026-12-10T06:11:02.5Z",
        "2026/12/10T06:11:02Z",
        "2026-12-10T06-11:02Z",
        "2026-12-10T06:11-02Z",
        "2026-12-1aT06:11:02Z",
        "2026-12-10T06:11:02z",
    ] {
        assert!(!is_utc_time(bad), "{bad}");
    }
}

#[test]
fn escaping_covers_markup_and_drops_control_characters() {
    assert_eq!(escape("a&b<c>d\"e'f"), "a&amp;b&lt;c&gt;d&quot;e&apos;f");
    assert_eq!(escape("x\u{0}y\u{1b}z\t\n\r"), "xyz\t\n\r");
}

#[test]
fn the_search_asks_for_the_inbox_of_the_mailbox_since_the_watermark() {
    let xml = find_since("service@ulb.example", "2026-12-10T06:00:00Z");
    let doc = Document::parse(&xml).unwrap();
    let find = doc
        .descendants()
        .find(|n| n.has_tag_name((NS_MESSAGES, "FindItem")))
        .unwrap();
    assert_eq!(find.attribute("Traversal"), Some("Shallow"));
    let address = doc
        .descendants()
        .find(|n| n.has_tag_name((NS_TYPES, "EmailAddress")))
        .unwrap();
    assert_eq!(address.text(), Some("service@ulb.example"));
    let folder = doc
        .descendants()
        .find(|n| n.has_tag_name((NS_TYPES, "DistinguishedFolderId")))
        .unwrap();
    assert_eq!(folder.attribute("Id"), Some("inbox"));
    let constant = doc
        .descendants()
        .find(|n| n.has_tag_name((NS_TYPES, "Constant")))
        .unwrap();
    assert_eq!(constant.attribute("Value"), Some("2026-12-10T06:00:00Z"));
    let view = doc
        .descendants()
        .find(|n| n.has_tag_name((NS_MESSAGES, "IndexedPageItemView")))
        .unwrap();
    assert_eq!(view.attribute("MaxEntriesReturned"), Some("50"));
    let version = doc
        .descendants()
        .find(|n| n.has_tag_name((NS_TYPES, "RequestServerVersion")))
        .unwrap();
    assert_eq!(version.attribute("Version"), Some(VERSION));
    assert!(xml.contains("<t:IsGreaterThanOrEqualTo>"));
    assert!(xml.contains("<t:FieldOrder Order=\"Ascending\">"));
}

#[test]
fn requests_escape_what_they_carry() {
    let xml = find_since("a<b>@x.de", "\"><x");
    assert!(Document::parse(&xml).is_ok());
    assert!(xml.contains("a&lt;b&gt;@x.de"));
    let xml = get_mime(&["id\"1".to_owned(), "id2".to_owned()]);
    let doc = Document::parse(&xml).unwrap();
    let ids: Vec<&str> = doc
        .descendants()
        .filter(|n| n.has_tag_name((NS_TYPES, "ItemId")))
        .filter_map(|n| n.attribute("Id"))
        .collect();
    assert_eq!(ids, ["id\"1", "id2"]);
    assert!(xml.contains("<t:IncludeMimeContent>true</t:IncludeMimeContent>"));
}

fn found(items: &str) -> String {
    answer(&format!(
        "<m:FindItemResponse><m:ResponseMessages>\
         <m:FindItemResponseMessage ResponseClass=\"Success\"><m:ResponseCode>NoError</m:ResponseCode>\
         <m:RootFolder TotalItemsInView=\"2\" IncludesLastItemInRange=\"true\"><t:Items>{items}</t:Items>\
         </m:RootFolder></m:FindItemResponseMessage></m:ResponseMessages></m:FindItemResponse>"
    ))
}

#[test]
fn the_search_answer_gives_ids_and_receive_times_in_order() {
    let xml = found(
        "<t:Message><t:ItemId Id=\"AAA=\" ChangeKey=\"c1\"/>\
         <t:DateTimeReceived>2026-12-10T06:00:00Z</t:DateTimeReceived></t:Message>\
         <t:Message><t:ItemId Id=\"BBB=\" ChangeKey=\"c2\"/>\
         <t:DateTimeReceived> 2026-12-10T06:01:00Z </t:DateTimeReceived></t:Message>",
    );
    assert_eq!(
        read_find(&xml),
        Ok(vec![
            Found {
                id: "AAA=".to_owned(),
                received: "2026-12-10T06:00:00Z".to_owned()
            },
            Found {
                id: "BBB=".to_owned(),
                received: "2026-12-10T06:01:00Z".to_owned()
            },
        ])
    );
    assert_eq!(read_find(&found("")), Ok(Vec::new()));
}

#[test]
fn an_item_without_id_or_time_makes_the_answer_invalid() {
    for item in [
        "<t:Message><t:ItemId Id=\"\"/><t:DateTimeReceived>2026-12-10T06:00:00Z</t:DateTimeReceived></t:Message>",
        "<t:Message><t:ItemId/><t:DateTimeReceived>2026-12-10T06:00:00Z</t:DateTimeReceived></t:Message>",
        "<t:Message><t:ItemId Id=\"A\"/></t:Message>",
        "<t:Message><t:ItemId Id=\"A\"/><t:DateTimeReceived>gestern</t:DateTimeReceived></t:Message>",
    ] {
        assert_eq!(
            read_find(&found(item)).map_err(|e| e.code),
            Err("Invalid".to_owned()),
            "{item}"
        );
    }
}

#[test]
fn error_responses_and_faults_carry_their_code() {
    let error = answer(
        "<m:FindItemResponse><m:ResponseMessages><m:FindItemResponseMessage ResponseClass=\"Error\">\
         <m:MessageText>The SMTP address has no mailbox associated with it.</m:MessageText>\
         <m:ResponseCode>ErrorNonExistentMailbox</m:ResponseCode>\
         </m:FindItemResponseMessage></m:ResponseMessages></m:FindItemResponse>",
    );
    let refused = read_find(&error).unwrap_err();
    assert_eq!(refused.code, "ErrorNonExistentMailbox");
    assert_eq!(refused.message, "The SMTP address has no mailbox associated with it.");
    assert!(!refused.is_temporary());
    assert_eq!(
        refused.to_string(),
        "EWS ErrorNonExistentMailbox: The SMTP address has no mailbox associated with it."
    );

    let busy = answer(
        "<s:Fault><faultcode>a:ErrorServerBusy</faultcode><faultstring>The server cannot service this \
         request right now.</faultstring><detail><e:ResponseCode xmlns:e=\"http://schemas.microsoft.com/\
         exchange/services/2006/errors\">ErrorServerBusy</e:ResponseCode>\
         <t:ResponseCode>ErrorServerBusy</t:ResponseCode></detail></s:Fault>",
    );
    let fault = read_find(&busy).unwrap_err();
    assert_eq!(fault.code, "ErrorServerBusy");
    assert_eq!(fault.message, "The server cannot service this request right now.");
    assert!(fault.is_temporary());

    let plain = answer("<s:Fault><faultcode>s:Client</faultcode><faultstring>bad</faultstring></s:Fault>");
    assert_eq!(
        read_find(&plain),
        Err(EwsError {
            code: "s:Client".to_owned(),
            message: "bad".to_owned()
        })
    );
    assert_eq!(
        read_mime(&plain).map(|_| ()),
        Err(EwsError {
            code: "s:Client".to_owned(),
            message: "bad".to_owned()
        })
    );
}

#[test]
fn temporary_codes() {
    for code in [
        "ErrorServerBusy",
        "ErrorTimeoutExpired",
        "ErrorInternalServerTransientError",
        "ErrorMailboxMoveInProgress",
        "ErrorMailboxStoreUnavailable",
        "ErrorConnectionFailed",
    ] {
        assert!(
            EwsError {
                code: code.to_owned(),
                message: String::new()
            }
            .is_temporary(),
            "{code}"
        );
    }
    assert!(!EwsError::invalid("x").is_temporary());
}

#[test]
fn answers_that_are_no_ews_answers_are_invalid() {
    for xml in [
        "not xml",
        "<html><body>Login</body></html>",
        &format!("<s:Envelope xmlns:s=\"{NS_SOAP}\"/>"),
        &answer(""),
    ] {
        let error = read_find(xml).unwrap_err();
        assert_eq!(error.code, "Invalid", "{xml}");
    }
    assert_eq!(read_mime("<x/>").unwrap_err().code, "Invalid");
}

#[test]
fn the_mime_answer_decodes_each_item_and_keeps_item_errors_apart() {
    let mime = STANDARD.encode(b"From: max@example.org\r\n\r\nHallo");
    let wrapped = format!("{}\n{}", &mime[..10], &mime[10..]);
    let xml = answer(&format!(
        "<m:GetItemResponse><m:ResponseMessages>\
         <m:GetItemResponseMessage ResponseClass=\"Success\"><m:ResponseCode>NoError</m:ResponseCode>\
         <m:Items><t:Message><t:MimeContent CharacterSet=\"UTF-8\">{wrapped}</t:MimeContent>\
         <t:ItemId Id=\"AAA=\"/></t:Message></m:Items></m:GetItemResponseMessage>\
         <m:GetItemResponseMessage ResponseClass=\"Error\"><m:MessageText>gone</m:MessageText>\
         <m:ResponseCode>ErrorItemNotFound</m:ResponseCode><m:Items/></m:GetItemResponseMessage>\
         <m:GetItemResponseMessage ResponseClass=\"Success\"><m:ResponseCode>NoError</m:ResponseCode>\
         <m:Items><t:Message><t:MimeContent>!!!</t:MimeContent><t:ItemId Id=\"CCC=\"/></t:Message></m:Items>\
         </m:GetItemResponseMessage>\
         <m:GetItemResponseMessage ResponseClass=\"Success\"><m:ResponseCode>NoError</m:ResponseCode>\
         <m:Items><t:Message><t:ItemId Id=\"DDD=\"/></t:Message></m:Items></m:GetItemResponseMessage>\
         </m:ResponseMessages></m:GetItemResponse>"
    ));
    let fetched = read_mime(&xml).unwrap();
    assert_eq!(fetched.len(), 4);
    assert_eq!(
        fetched[0],
        ("AAA=".to_owned(), Ok(b"From: max@example.org\r\n\r\nHallo".to_vec()))
    );
    assert_eq!(
        fetched[1],
        (
            String::new(),
            Err(EwsError {
                code: "ErrorItemNotFound".to_owned(),
                message: "gone".to_owned()
            })
        )
    );
    assert_eq!(fetched[2].0, "CCC=");
    assert!(
        fetched[2]
            .1
            .as_ref()
            .unwrap_err()
            .message
            .starts_with("MimeContent is not base64")
    );
    assert_eq!(fetched[3].1.as_ref().unwrap_err().message, "an item has no MimeContent");
}

#[test]
fn the_watermark_stops_before_the_first_temporary_failure() {
    let at = |id: &str, time: &str| Found {
        id: id.to_owned(),
        received: time.to_owned(),
    };
    let (a, b, c) = (
        at("a", "2026-12-10T06:00:00Z"),
        at("b", "2026-12-10T06:01:00Z"),
        at("c", "2026-12-10T06:02:00Z"),
    );
    let old = "2026-12-10T05:00:00Z";
    assert_eq!(next_watermark(old, &[]), old);
    assert_eq!(
        next_watermark(old, &[(&a, Taken::Yes), (&b, Taken::Refused), (&c, Taken::Yes)]),
        c.received
    );
    assert_eq!(
        next_watermark(old, &[(&a, Taken::Yes), (&b, Taken::Later), (&c, Taken::Yes)]),
        a.received
    );
    assert_eq!(next_watermark(old, &[(&a, Taken::Later), (&b, Taken::Yes)]), old);
    assert_eq!(
        next_watermark("2026-12-10T07:00:00Z", &[(&a, Taken::Yes)]),
        "2026-12-10T07:00:00Z"
    );
}

/// Every permutation of every subset of `items`.
fn arrangements<T: Clone>(items: &[T]) -> Vec<Vec<T>> {
    let mut all = vec![Vec::new()];
    for (index, item) in items.iter().enumerate() {
        let rest: Vec<T> = items
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != index)
            .map(|(_, item)| item.clone())
            .collect();
        for mut tail in arrangements(&rest) {
            tail.insert(0, item.clone());
            all.push(tail);
        }
    }
    all
}

/// Generic: whatever Exchange leaves out, adds or reorders, a mail never
/// gets the result of another mail.
#[test]
fn fetched_entries_never_go_to_the_wrong_mail() {
    let ids: Vec<String> = ["A", "B", "C"].iter().map(|id| (*id).to_owned()).collect();
    let entry = |id: &str| -> Fetched { (id.to_owned(), Ok(id.as_bytes().to_vec())) };
    let entries = vec![entry("A"), entry("B"), entry("C"), entry("X")];
    let mut checked = 0;
    for fetched in arrangements(&entries) {
        let paired = pair_fetched(&ids, fetched.clone());
        assert_eq!(paired.len(), ids.len());
        for (wanted, result) in ids.iter().zip(&paired) {
            if let Some(result) = result {
                assert_eq!(result.as_deref(), Ok(wanted.as_bytes()), "{fetched:?}");
            } else {
                assert!(
                    !fetched.iter().any(|(id, _)| id == wanted),
                    "{wanted} was sent but not paired: {fetched:?}"
                );
            }
        }
        checked += 1;
    }
    assert_eq!(checked, 65);
}

#[test]
fn entries_without_an_id_count_only_in_request_order() {
    let ids: Vec<String> = vec!["A".to_owned(), "B".to_owned()];
    let gone = || EwsError {
        code: "ErrorItemNotFound".to_owned(),
        message: "gone".to_owned(),
    };
    // One message per ID in order: an error without ID belongs to its place.
    let paired = pair_fetched(
        &ids,
        vec![(String::new(), Err(gone())), ("B".to_owned(), Ok(b"B".to_vec()))],
    );
    assert_eq!(paired, vec![Some(Err(gone())), Some(Ok(b"B".to_vec()))]);
    // One message short: the error cannot be placed, so neither mail takes it.
    let paired = pair_fetched(&ids, vec![(String::new(), Err(gone()))]);
    assert_eq!(paired, vec![None, None]);
    // A failed request: every mail waits for the next poll.
    assert_eq!(pair_fetched(&ids, Vec::new()), vec![None, None]);
}

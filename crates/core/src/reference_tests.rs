use super::*;
use crate::class::InformationClass::{V1, V2, V3, V4};

fn id(text: &str) -> RefId {
    text.parse().expect("valid ID")
}

fn spec(prefix: &str, bundle: &str, class: InformationClass) -> TypeSpec {
    TypeSpec {
        prefix: prefix.to_owned(),
        bundle: bundle.to_owned(),
        class,
    }
}

#[test]
fn an_id_is_a_prefix_and_a_number() {
    let parsed = id("WI-405");
    assert_eq!(parsed.prefix(), "WI");
    assert_eq!(parsed.number(), 405);
    assert_eq!(parsed.to_string(), "WI-405");
    assert_eq!(RefId::new("ORG", 3), Ok(id("ORG-3")));
}

#[test]
fn malformed_ids_are_refused_with_the_text() {
    for text in [
        "",
        "WI",
        "WI-",
        "-1",
        "WI-0",
        "WI-01",
        "wi-1",
        "W-1",
        "ABCDEFG-1",
        "1A-1",
        "WI-1a",
        "WI--1",
        "WI-+1",
        "WI- 1",
        "WI-1234567890123456",
        "WÄ-1",
    ] {
        assert_eq!(
            text.parse::<RefId>(),
            Err(RefError::Malformed(text.to_owned())),
            "{text:?}"
        );
    }
    assert_eq!(RefId::new("wi", 1), Err(RefError::Malformed("wi-1".to_owned())));
    assert_eq!(RefId::new("WI", 0), Err(RefError::Malformed("WI-0".to_owned())));
    assert_eq!(
        RefError::Malformed("x".to_owned()).to_string(),
        "`x` is not an artifact ID like `WI-405`"
    );
}

#[test]
fn prefix_rule_has_exact_bounds() {
    let valid = ["WI", "ABCDEF", "A1", "Z9Z9Z9"];
    let invalid = ["", "W", "ABCDEFG", "1A", "Wi", "W-", "@A", "A["];
    assert_eq!(valid.map(prefix_is_valid), [true; 4]);
    assert_eq!(invalid.map(prefix_is_valid), [false; 8]);
}

#[test]
fn number_has_at_most_fifteen_digits() {
    assert_eq!(id("WI-999999999999999").number(), 999_999_999_999_999);
    assert!("WI-1000000000000000".parse::<RefId>().is_err());
    assert_eq!(MAX_DIGITS, 15);
}

/// The cases of `reference_cases.json`, shared with the browser's tests.
fn cases() -> Vec<(String, Vec<String>)> {
    let file: serde_json::Value = serde_json::from_str(include_str!("reference_cases.json")).expect("valid JSON");
    file["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .map(|case| {
            let text = case["text"].as_str().expect("text").to_owned();
            let ids = case["ids"]
                .as_array()
                .expect("ids")
                .iter()
                .map(|id| id.as_str().expect("id").to_owned())
                .collect();
            (text, ids)
        })
        .collect()
}

#[test]
fn scan_agrees_with_the_shared_cases() {
    let cases = cases();
    assert!(cases.len() >= 15, "cases file not read: {}", cases.len());
    for (text, expected) in cases {
        let found: Vec<String> = scan(&text).into_iter().map(|found| found.id.to_string()).collect();
        assert_eq!(found, expected, "{text:?}");
    }
}

#[test]
fn scan_reports_byte_ranges() {
    let text = "Ä WI-4 und ORG-12";
    let found = scan(text);
    assert_eq!(found.len(), 2);
    assert_eq!(&text[found[0].start..found[0].end], "WI-4");
    assert_eq!(found[0].start, 3);
    assert_eq!(&text[found[1].start..found[1].end], "ORG-12");
    assert_eq!(found[1].end, text.len());
    assert_eq!(found[1].id, id("ORG-12"));
}

#[test]
fn distinct_ids_keep_first_order_and_refuse_more_than_the_limit() {
    assert_eq!(
        distinct_ids("WI-2 ORG-1 WI-2 WI-1"),
        Ok(vec![id("WI-2"), id("ORG-1"), id("WI-1")])
    );
    let text = |count: usize| {
        (1..=count)
            .map(|number| format!("WI-{number} WI-1"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let ids = distinct_ids(&text(MAX_RESOLVE)).unwrap();
    assert_eq!(ids.len(), MAX_RESOLVE);
    assert_eq!(ids[MAX_RESOLVE - 1], RefId::new("WI", MAX_RESOLVE as u64).unwrap());
    assert_eq!(distinct_ids(&text(MAX_RESOLVE + 1)), Err(RefError::TooMany));
    assert_eq!(MAX_RESOLVE, 50);
    assert_eq!(RefError::TooMany.to_string(), "at most 50 distinct IDs per request");
}

#[test]
fn the_longest_id_has_twenty_two_characters() {
    assert_eq!(MAX_ID_LEN, 22);
    assert_eq!(id("ABCDEF-123456789012345").to_string().len(), MAX_ID_LEN);
}

#[test]
fn valid_types_pass() {
    let types = [
        spec("WI", "work-items", V2),
        spec("ORG", "core", V1),
        spec("PA", "core", V3),
    ];
    assert_eq!(check_types(&types, Zone::V3, &["work-items"]), vec![]);
    assert_eq!(check_types(&types[..2], Zone::N, &["work-items"]), vec![]);
}

#[test]
fn a_v3_type_cannot_start_in_zone_n_and_v4_nowhere() {
    let types = [spec("PA", "core", V3), spec("XX", "core", V4)];
    assert_eq!(
        check_types(&types, Zone::N, &[]),
        vec![
            TypeError::Refused {
                prefix: "PA".to_owned(),
                class: V3,
                zone: Zone::N
            },
            TypeError::Refused {
                prefix: "XX".to_owned(),
                class: V4,
                zone: Zone::N
            },
        ]
    );
    assert_eq!(
        check_types(&types, Zone::V3, &[]),
        vec![TypeError::Refused {
            prefix: "XX".to_owned(),
            class: V4,
            zone: Zone::V3
        }]
    );
    assert_eq!(
        check_types(&types[..1], Zone::N, &[])[0].to_string(),
        "artifact prefix `PA` is V3, which zone N does not admit"
    );
}

#[test]
fn invalid_duplicate_and_orphan_types_are_reported_sorted() {
    let types = [
        spec("WI", "work-items", V2),
        spec("wi", "core", V2),
        spec("WI", "tickets", V2),
    ];
    assert_eq!(
        check_types(&types, Zone::N, &["work-items"]),
        vec![
            TypeError::DuplicatePrefix("WI".to_owned()),
            TypeError::UnknownBundle {
                prefix: "WI".to_owned(),
                bundle: "tickets".to_owned()
            },
            TypeError::InvalidPrefix("wi".to_owned()),
        ]
    );
    assert_eq!(
        TypeError::DuplicatePrefix("WI".to_owned()).to_string(),
        "artifact prefix `WI` is registered twice"
    );
    assert_eq!(
        TypeError::InvalidPrefix("wi".to_owned()).to_string(),
        "artifact prefix `wi` must be 2 to 6 characters of A-Z or 0-9, a letter first"
    );
    assert_eq!(
        TypeError::UnknownBundle {
            prefix: "WI".to_owned(),
            bundle: "tickets".to_owned()
        }
        .to_string(),
        "artifact prefix `WI` belongs to the unknown bundle `tickets`"
    );
}

#[test]
fn a_badge_shows_only_what_zone_and_type_admit() {
    assert!(may_show(Zone::N, V2, V1));
    assert!(may_show(Zone::N, V2, V2));
    assert!(!may_show(Zone::N, V2, V3), "a resolver may not report above its type");
    assert!(!may_show(Zone::N, V3, V3), "zone N never shows V3 (Z2)");
    assert!(may_show(Zone::V3, V3, V3));
    assert!(!may_show(Zone::V3, V4, V4));
    assert!(!may_show(Zone::V3, V3, V4));
}

#[test]
fn links_have_no_direction_and_never_point_to_themselves() {
    let (a, b) = link_ends(id("WI-2"), id("ORG-9")).unwrap();
    assert_eq!((a.clone(), b.clone()), (id("ORG-9"), id("WI-2")));
    assert_eq!(link_ends(id("ORG-9"), id("WI-2")), Ok((a.clone(), b.clone())));
    assert_eq!(link_ends(id("WI-2"), id("WI-10")), Ok((id("WI-2"), id("WI-10"))));
    assert_eq!(link_ends(id("WI-2"), id("WI-2")), Err(RefError::SelfLink));
    assert_eq!(RefError::SelfLink.to_string(), "an artifact cannot be linked to itself");
    assert_eq!(other_end(&a, &b, &id("ORG-9")), Some(&b));
    assert_eq!(other_end(&a, &b, &id("WI-2")), Some(&a));
    assert_eq!(other_end(&a, &b, &id("WI-3")), None);
}

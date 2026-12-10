use super::*;

#[test]
fn origins_round_trip_through_their_keys() {
    let keys: Vec<&str> = Origin::ALL.iter().map(|origin| origin.key()).collect();
    assert_eq!(keys, ["upload", "work-item", "wiki", "chat", "ticket"]);
    for origin in Origin::ALL {
        assert_eq!(origin.key().parse::<Origin>(), Ok(origin));
        assert_eq!(origin.to_string(), origin.key());
    }
    assert_eq!("mail".parse::<Origin>(), Err(UnknownOrigin("mail".to_owned())));
    assert!(UnknownOrigin("x".into()).to_string().contains("`x` is not an origin"));
}

#[test]
fn names_are_trimmed_single_segments() {
    assert_eq!(check_name("  Bericht 2026.pdf "), Ok("Bericht 2026.pdf".to_owned()));
    assert_eq!(check_name("Ärger.txt"), Ok("Ärger.txt".to_owned()));
    assert_eq!(check_name("..x"), Ok("..x".to_owned()));
    assert_eq!(check_name("   "), Err(FileError::EmptyName));
    for bad in ["a/b", "a\\b", "a\nb", "a\u{7f}b", ".", ".."] {
        assert_eq!(check_name(bad), Err(FileError::BadName), "{bad:?}");
    }
}

#[test]
fn names_end_at_255_bytes() {
    let longest = "a".repeat(MAX_NAME_BYTES);
    assert_eq!(check_name(&longest), Ok(longest.clone()));
    assert_eq!(check_name(&format!("{longest}b")), Err(FileError::LongName));
    // Bytes, not characters: 128 two-byte letters are 256 bytes.
    assert_eq!(check_name(&"ä".repeat(128)), Err(FileError::LongName));
}

#[test]
fn sizes_end_at_ten_mebibytes() {
    assert_eq!(MAX_BYTES, 10_485_760);
    assert_eq!(check_size(0), Ok(()));
    assert_eq!(check_size(MAX_BYTES), Ok(()));
    assert_eq!(check_size(MAX_BYTES + 1), Err(FileError::TooLarge));
    assert_eq!(FileError::TooLarge.to_string(), "the file is larger than 10 MiB");
}

#[test]
fn content_travels_as_base64() {
    assert_eq!(encode(b"Hallo"), "SGFsbG8=");
    assert_eq!(decode(" SGFsbG8=\n"), Ok(b"Hallo".to_vec()));
    assert_eq!(decode(""), Ok(Vec::new()));
    assert_eq!(decode("SGFsbG8"), Err(FileError::NotBase64), "padding is required");
    assert_eq!(decode("S*Fs"), Err(FileError::NotBase64));
}

#[test]
fn oversized_base64_is_refused_before_decoding() {
    assert_eq!(MAX_API_BYTES, 1_048_576);
    // 1 MiB is not a multiple of 3: the last group carries padding.
    let largest = encode(&vec![0; MAX_API_BYTES]);
    assert!(largest.ends_with('='));
    assert_eq!(decode(&largest).map(|bytes| bytes.len()), Ok(MAX_API_BYTES));
    let over = encode(&vec![0; MAX_API_BYTES + 1]);
    assert_eq!(decode(&over), Err(FileError::TooLargeForApi));
    // Not base64 at all, but too long: the length decides first.
    assert_eq!(
        decode(&"*".repeat(MAX_API_BYTES / 3 * 4 + 8)),
        Err(FileError::TooLargeForApi)
    );
    assert!(FileError::TooLargeForApi.to_string().contains("at most 1 MiB"));
}

#[test]
fn storage_paths_hold_numbers_only() {
    assert_eq!(storage_path(3, 41), "spaces/3/41");
}

#[test]
fn content_type_falls_back_to_bytes() {
    assert_eq!(content_type(b"%PDF-1.7\n"), "application/pdf");
    assert_eq!(content_type(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR"), "image/png");
    assert_eq!(
        content_type(b"Hallo Welt"),
        "application/octet-stream",
        "plain text has no signature"
    );
    assert_eq!(content_type(b""), "application/octet-stream");
}

#[test]
fn downloads_are_attachments_with_a_safe_name() {
    assert_eq!(
        disposition("Bericht 1.pdf"),
        "attachment; filename=\"Bericht 1.pdf\"; filename*=UTF-8''Bericht%201.pdf"
    );
    assert_eq!(
        disposition("Ä\"b\\%;~.txt"),
        "attachment; filename=\"__b__;~.txt\"; filename*=UTF-8''%C3%84%22b%5C%25%3B~.txt"
    );
    assert_eq!(
        disposition("a!#$&+-.^_`|~z"),
        "attachment; filename=\"a!#$&+-.^_`|~z\"; filename*=UTF-8''a!#$&+-.^_`|~z"
    );
}

#[test]
fn sort_keys_fall_back_to_name() {
    for sort in Sort::ALL {
        assert_eq!(Sort::parse(Some(sort.key())), sort);
    }
    assert_eq!(Sort::parse(None), Sort::Name);
    assert_eq!(Sort::parse(Some("size")), Sort::Name);
}

fn listed() -> Vec<(u64, &'static str, u64, &'static str)> {
    vec![
        (1, "b.txt", 10, "2026-12-10T08:00:00Z"),
        (2, "A.txt", 30, "2026-12-09T08:00:00Z"),
        (3, "c.txt", 20, "2026-12-11T08:00:00Z"),
        (4, "a.TXT", 30, "2026-12-11T08:00:00Z"),
    ]
}

fn ids(sort: Sort) -> Vec<u64> {
    let mut files = listed();
    order(&mut files, sort, |file| SortFields {
        id: file.0,
        name: file.1,
        size: file.2,
        uploaded_at: file.3,
    });
    files.iter().map(|file| file.0).collect()
}

#[test]
fn lists_are_ordered_with_ties_by_id() {
    assert_eq!(ids(Sort::Name), [2, 4, 1, 3]);
    assert_eq!(ids(Sort::Newest), [3, 4, 1, 2]);
    assert_eq!(ids(Sort::Largest), [2, 4, 3, 1]);
}

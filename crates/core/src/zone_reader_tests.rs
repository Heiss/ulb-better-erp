use super::*;

#[test]
fn a_token_is_48_letters_and_digits() {
    assert!(is_token(&"aZ09".repeat(12)));
    assert!(!is_token(&"a".repeat(47)));
    assert!(!is_token(&"a".repeat(49)));
    assert!(!is_token(""));
    assert!(!is_token(&format!("{}-", "a".repeat(47))));
    assert!(!is_token(&format!("{}ä", "a".repeat(46))), "48 bytes, not ASCII");
    assert!(!is_token(&format!("{} ", "a".repeat(47))));
}

#[test]
fn the_stored_hash_is_sha256_hex() {
    assert_eq!(
        token_hash("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(token_hash("").len(), 64);
    assert_ne!(token_hash("a"), token_hash("b"));
}

#[test]
fn a_read_only_account_runs_get_only() {
    assert!(may_run("GET"));
    for method in ["POST", "PUT", "PATCH", "DELETE", "get", "HEAD", ""] {
        assert!(!may_run(method), "{method}");
    }
}

#[test]
fn the_client_reaches_only_plain_paths_below_api() {
    assert_eq!(
        api_url("https://n.example.test", "/api/org/units"),
        Ok("https://n.example.test/api/org/units".into())
    );
    assert_eq!(
        api_url("https://n.example.test/base//", "/api/x"),
        Ok("https://n.example.test/base/api/x".into())
    );
    for path in ["/mcp", "api/x", "/apix/y", "/API/x", "", "/login"] {
        assert_eq!(
            api_url("https://n", path),
            Err(ApiPathError::NotApi(path.into())),
            "{path}"
        );
    }
    for path in [
        "/api/../logout",
        "/api/x/..",
        "/api/./x",
        "/api//x",
        "/api/x?y=1",
        "/api/x#y",
        "/api/x\\y",
        "/api/x y",
        "/api/x\ny",
        "/api/%2e%2e/logout",
    ] {
        assert_eq!(
            api_url("https://n", path),
            Err(ApiPathError::NotPlain(path.into())),
            "{path}"
        );
    }
    assert_eq!(ApiPathError::NotApi("/x".into()).to_string(), "`/x` is not below /api/");
}

#[test]
fn the_host_header_is_the_authority_of_the_browser_address_of_n() {
    // #213: N trusts only the host of its APP_URL.
    assert_eq!(host_header("http://localhost:8000"), "localhost:8000");
    assert_eq!(host_header("https://erp.example.test/base/"), "erp.example.test");
    assert_eq!(host_header("https://erp.example.test:8443"), "erp.example.test:8443");
    assert_eq!(host_header("http://[::1]:8000/"), "[::1]:8000");
}

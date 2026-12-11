use std::collections::HashMap;
use std::net::IpAddr;

use super::*;
use crate::class::Zone;

fn ip(text: &str) -> IpAddr {
    text.parse().unwrap_or_else(|_| panic!("{text}"))
}

fn range(text: &str) -> IpRange {
    text.parse().unwrap_or_else(|error| panic!("{text}: {error}"))
}

// --- IP ranges

#[test]
fn a_network_contains_its_addresses_and_nothing_else() {
    let net = range("10.20.0.0/16");
    assert!(net.contains(ip("10.20.0.0")));
    assert!(net.contains(ip("10.20.255.255")));
    assert!(!net.contains(ip("10.21.0.0")));
    assert!(!net.contains(ip("10.19.255.255")));
    let six = range("2001:db8::/32");
    assert!(six.contains(ip("2001:db8:ffff::1")));
    assert!(!six.contains(ip("2001:db9::1")));
}

#[test]
fn a_bare_address_is_one_host() {
    let host = range("192.0.2.7");
    assert!(host.contains(ip("192.0.2.7")));
    assert!(!host.contains(ip("192.0.2.6")));
    assert!(!host.contains(ip("192.0.2.8")));
    assert_eq!(host.to_string(), "192.0.2.7/32");
    let six = range("::1");
    assert!(six.contains(ip("::1")));
    assert!(!six.contains(ip("::2")));
}

#[test]
fn odd_prefixes_mask_exactly() {
    let net = range("192.0.2.128/25");
    assert!(net.contains(ip("192.0.2.128")));
    assert!(net.contains(ip("192.0.2.255")));
    assert!(!net.contains(ip("192.0.2.127")));
    let net = range("10.0.0.0/7");
    assert!(net.contains(ip("11.255.0.1")));
    assert!(!net.contains(ip("12.0.0.0")));
}

#[test]
fn ipv4_and_ipv6_do_not_mix_except_mapped_addresses() {
    let net = range("10.0.0.0/8");
    assert!(net.contains(ip("::ffff:10.1.2.3")));
    assert!(!net.contains(ip("::a01:203")));
    assert!(!range("::/96").contains(ip("0.0.0.1")));
    assert!(!range("0.0.0.0/0").contains(ip("2001:db8::1")));
    assert!(range("::ffff:10.0.0.0/8").contains(ip("10.1.1.1")));
}

#[test]
fn only_slash_zero_admits_everything() {
    assert!(range("0.0.0.0/0").is_everything());
    assert!(range("::/0").is_everything());
    assert!(!range("0.0.0.0/1").is_everything());
    assert!(range("0.0.0.0/0").contains(ip("203.0.113.9")));
}

#[test]
fn malformed_ranges_are_refused() {
    for text in [
        "",
        "10.0.0",
        "10.0.0.0/",
        "10.0.0.0/x",
        "10.0.0.0/-1",
        "host/8",
        "10.0.0.0/8/8",
    ] {
        assert_eq!(text.parse::<IpRange>(), Err(RangeError::Invalid(text.into())), "{text}");
    }
    assert_eq!(
        "10.0.0.0/33".parse::<IpRange>(),
        Err(RangeError::PrefixTooLong("10.0.0.0/33".into()))
    );
    assert_eq!(
        "10.0.0.0/300".parse::<IpRange>(),
        Err(RangeError::PrefixTooLong("10.0.0.0/300".into()))
    );
    assert_eq!(
        "::/129".parse::<IpRange>(),
        Err(RangeError::PrefixTooLong("::/129".into()))
    );
    assert!("::/128".parse::<IpRange>().is_ok());
    assert!("10.0.0.0/32".parse::<IpRange>().is_ok());
}

#[test]
fn host_bits_after_the_prefix_are_a_typo() {
    assert_eq!(
        "10.0.0.1/8".parse::<IpRange>(),
        Err(RangeError::HostBits("10.0.0.1/8".into()))
    );
    assert_eq!(
        "2001:db8::1/32".parse::<IpRange>(),
        Err(RangeError::HostBits("2001:db8::1/32".into()))
    );
    assert!("10.0.0.0/8".parse::<IpRange>().is_ok());
}

#[test]
fn a_list_is_separated_by_commas_or_spaces() {
    let ranges = IpRanges::parse(" 10.0.0.0/8,192.0.2.7\t2001:db8::/32 \n").unwrap_or_default();
    assert_eq!(ranges.ranges().len(), 3);
    assert!(ranges.contains(ip("10.9.9.9")));
    assert!(ranges.contains(ip("192.0.2.7")));
    assert!(ranges.contains(ip("2001:db8::5")));
    assert!(!ranges.contains(ip("192.0.2.8")));
    assert!(!IpRanges::default().contains(ip("127.0.0.1")));
    assert_eq!(
        IpRanges::parse("10.0.0.0/8, nope, 10.0.0.1/8"),
        Err(vec![
            RangeError::Invalid("nope".into()),
            RangeError::HostBits("10.0.0.1/8".into())
        ])
    );
}

// --- Settings

fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: HashMap<String, String> = pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
    move |name| map.get(name).cloned()
}

const V3_ENV: [(&str, &str); 3] = [
    (ALLOWED_IPS, "10.20.0.0/16"),
    (N_URL, "https://erp.example.test"),
    (N_API_TOKEN_FILE, "/run/secrets/n_api_token"),
];

#[test]
fn zone_n_needs_nothing() {
    assert_eq!(
        check_settings(Zone::N, env(&[])),
        Ok(ZoneSettings {
            zone: Zone::N,
            allowed: IpRanges::default(),
            n_url: None,
            n_api_url: None,
            n_api_token_file: None,
            v3_url: None,
            proxies: Vec::new(),
        })
    );
    let settings = check_settings(Zone::N, env(&[(V3_URL, " https://v3.example.test/ ")])).ok();
    assert_eq!(settings.and_then(|s| s.v3_url), Some("https://v3.example.test/".into()));
}

#[test]
fn zone_v3_needs_its_networks_the_address_of_n_and_the_reader_token() {
    assert_eq!(
        check_settings(Zone::V3, env(&[(ALLOWED_IPS, "  ")])),
        Err(vec![
            SettingError::Missing {
                name: ALLOWED_IPS,
                zone: Zone::V3
            },
            SettingError::Missing {
                name: N_URL,
                zone: Zone::V3
            },
            SettingError::Missing {
                name: N_API_TOKEN_FILE,
                zone: Zone::V3
            },
        ])
    );
    let settings = check_settings(Zone::V3, env(&V3_ENV)).unwrap_or_else(|errors| panic!("{errors:?}"));
    assert_eq!(settings.zone, Zone::V3);
    assert!(settings.allowed.contains(ip("10.20.1.1")));
    assert_eq!(settings.n_url.as_deref(), Some("https://erp.example.test"));
    assert_eq!(
        settings.n_api_url.as_deref(),
        Some("https://erp.example.test"),
        "N's API defaults to the browser address"
    );
    assert_eq!(settings.n_api_token_file.as_deref(), Some("/run/secrets/n_api_token"));
    assert_eq!(settings.v3_url, None);
}

#[test]
fn zone_n_holds_no_setting_of_zone_v3() {
    let errors = check_settings(Zone::N, env(&V3_ENV)).err().unwrap_or_default();
    assert_eq!(
        errors,
        vec![
            SettingError::OtherZone {
                name: ALLOWED_IPS,
                belongs_to: Zone::V3,
                zone: Zone::N
            },
            SettingError::OtherZone {
                name: N_URL,
                belongs_to: Zone::V3,
                zone: Zone::N
            },
            SettingError::OtherZone {
                name: N_API_TOKEN_FILE,
                belongs_to: Zone::V3,
                zone: Zone::N
            },
        ]
    );
    assert_eq!(
        errors[2].to_string(),
        "`ZONE_N_API_TOKEN_FILE` belongs to zone V3, not to zone N"
    );
}

#[test]
fn zone_v3_holds_no_setting_of_zone_n() {
    let mut pairs = V3_ENV.to_vec();
    pairs.push((V3_URL, "https://v3.example.test"));
    assert_eq!(
        check_settings(Zone::V3, env(&pairs)),
        Err(vec![SettingError::OtherZone {
            name: V3_URL,
            belongs_to: Zone::N,
            zone: Zone::V3
        }])
    );
}

#[test]
fn networks_that_admit_everyone_or_are_malformed_stop_the_start() {
    let with = |ranges: &str| {
        let mut pairs = V3_ENV.to_vec();
        pairs[0] = (ALLOWED_IPS, ranges);
        check_settings(Zone::V3, env(&pairs))
    };
    assert_eq!(
        with("10.0.0.0/8, 0.0.0.0/0"),
        Err(vec![SettingError::Everything("0.0.0.0/0".into())])
    );
    assert_eq!(with("::/0"), Err(vec![SettingError::Everything("::/0".into())]));
    assert_eq!(
        with("10.0.0.1/8"),
        Err(vec![SettingError::Range(RangeError::HostBits("10.0.0.1/8".into()))])
    );
    assert_eq!(
        SettingError::Everything("::/0".into()).to_string(),
        "`ZONE_V3_ALLOWED_IPS` admits every address (`::/0`); name the networks of zone V3"
    );
}

#[test]
fn addresses_are_https_or_localhost_without_user_query_or_fragment() {
    for good in [
        "https://erp.example.test",
        "https://erp.example.test:8443/base/",
        "http://localhost:8000",
        "http://localhost",
        "http://127.0.0.1:8001/",
        "http://[::1]:8000",
    ] {
        assert!(is_plain_url(good), "{good}");
    }
    for bad in [
        "http://erp.example.test",
        "http://localhost.evil.test",
        "ftp://erp.example.test",
        "https://",
        "https://user:pw@erp.example.test",
        "https://erp.example.test/?token=x",
        "https://erp.example.test/#x",
        "https://erp .example.test",
        "erp.example.test",
    ] {
        assert!(!is_plain_url(bad), "{bad}");
    }
    let mut pairs = V3_ENV.to_vec();
    pairs[1] = (N_URL, "http://erp.example.test");
    assert_eq!(
        check_settings(Zone::V3, env(&pairs)),
        Err(vec![SettingError::Url(N_URL)])
    );
    assert_eq!(
        check_settings(Zone::N, env(&[(V3_URL, "https://u@v3.example.test")])),
        Err(vec![SettingError::Url(V3_URL)])
    );
}

#[test]
fn the_api_of_n_may_have_its_own_internal_address() {
    // #213: in Compose the browser reaches N at localhost, V3's server only
    // through the gateway of the V3 network.
    let pairs = [V3_ENV.as_slice(), &[(N_API_URL, " http://172.30.231.1:8000 ")]].concat();
    let settings = check_settings(Zone::V3, env(&pairs)).unwrap_or_else(|errors| panic!("{errors:?}"));
    assert_eq!(settings.n_url.as_deref(), Some("https://erp.example.test"));
    assert_eq!(settings.n_api_url.as_deref(), Some("http://172.30.231.1:8000"));
    let refused = [V3_ENV.as_slice(), &[(N_API_URL, "http://erp.internal:8000")]].concat();
    assert_eq!(
        check_settings(Zone::V3, env(&refused)),
        Err(vec![SettingError::InternalUrl(N_API_URL)])
    );
    assert!(
        SettingError::InternalUrl(N_API_URL)
            .to_string()
            .contains("private IP address")
    );
    // Zone N holds it no more than any other V3 setting.
    assert_eq!(
        check_settings(Zone::N, env(&[(N_API_URL, "https://n.example.test")])),
        Err(vec![SettingError::OtherZone {
            name: N_API_URL,
            belongs_to: Zone::V3,
            zone: Zone::N
        }])
    );
}

#[test]
fn internal_addresses_allow_http_only_on_private_addresses() {
    for good in [
        "https://n-api.internal",
        "http://localhost:8000",
        "http://127.0.0.1",
        "http://[::1]:8000",
        "http://10.0.0.1:8000",
        "http://172.16.0.1",
        "http://172.31.255.254:80/base",
        "http://192.168.1.1",
        "http://[fd00::1]:8000",
        "http://[fc00::1]",
    ] {
        assert!(is_internal_url(good), "{good}");
    }
    for bad in [
        "http://n-api.internal",
        "http://172.32.0.1",
        "http://172.15.255.255",
        "http://192.0.2.1",
        "http://8.8.8.8",
        "http://[fe80::1]",
        "http://[2001:db8::1]",
        "http://[fd00::1",
        "http://10.0.0.1.evil.test",
        "http://10.0.0.1@evil.test",
        "http://10.0.0.1/?x=1",
        "http://10.0.0.1/#x",
        "ftp://10.0.0.1",
    ] {
        assert!(!is_internal_url(bad), "{bad}");
    }
    // The browser link stays stricter: no private address over http.
    assert!(!is_plain_url("http://10.0.0.1:8000"));
    assert!(!is_plain_url("http://[fd00::1]"));
}

#[test]
fn trusted_proxies_are_exactly_their_addresses_in_both_zones() {
    let n = check_settings(Zone::N, env(&[(TRUSTED_PROXIES, "172.30.230.10, 2001:db8::10")]));
    assert_eq!(n.map(|s| s.proxies), Ok(vec![ip("172.30.230.10"), ip("2001:db8::10")]));
    let v3 = [V3_ENV.as_slice(), &[(TRUSTED_PROXIES, " 192.0.2.9 ")]].concat();
    assert_eq!(
        check_settings(Zone::V3, env(&v3)).map(|s| s.proxies),
        Ok(vec![ip("192.0.2.9")])
    );
    // Not set or blank: no proxy is trusted.
    assert_eq!(
        check_settings(Zone::N, env(&[(TRUSTED_PROXIES, " ")])).map(|s| s.proxies),
        Ok(Vec::new())
    );
    // A mapped IPv4 address is compared as IPv4, as the framework does.
    assert_eq!(parse_proxies("::ffff:192.0.2.9"), Ok(vec![ip("192.0.2.9")]));
}

#[test]
fn a_trusted_proxy_is_never_a_network_a_wildcard_or_unspecified() {
    for entry in [
        "*",
        "10.0.0.0/8",
        "192.0.2.9/32",
        "0.0.0.0",
        "::",
        "proxy",
        "192.0.2.9:443",
        "[::1]",
    ] {
        assert_eq!(
            check_settings(Zone::N, env(&[(TRUSTED_PROXIES, entry)])),
            Err(vec![SettingError::Proxy(entry.into())]),
            "{entry}"
        );
    }
    let both = parse_proxies("192.0.2.1, *, 10.0.0.0/8");
    assert_eq!(
        both,
        Err(vec![
            SettingError::Proxy("*".into()),
            SettingError::Proxy("10.0.0.0/8".into())
        ])
    );
    assert!(
        SettingError::Proxy("*".into()).to_string().contains("TRUSTED_PROXIES"),
        "the message names the variable"
    );
}

#[test]
fn a_proxy_inside_the_networks_of_zone_v3_stops_the_start() {
    // Z11: a proxy that drops X-Forwarded-For makes every request the
    // proxy's; inside the allowed networks that would admit everyone.
    let inside = [V3_ENV.as_slice(), &[(TRUSTED_PROXIES, "192.0.2.9 10.20.0.5")]].concat();
    assert_eq!(
        check_settings(Zone::V3, env(&inside)),
        Err(vec![SettingError::ProxyAdmitted(ip("10.20.0.5"))])
    );
    let outside = [V3_ENV.as_slice(), &[(TRUSTED_PROXIES, "10.21.0.5")]].concat();
    assert!(check_settings(Zone::V3, env(&outside)).is_ok());
}

#[test]
fn every_setting_has_one_zone() {
    let mut names: Vec<&str> = SETTINGS.iter().map(|(name, ..)| *name).collect();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), SETTINGS.len());
    assert!(names.iter().all(|name| name.starts_with("ZONE_")));
}

// --- Second factor

/// RFC 6238 appendix B, SHA-1, secret "12345678901234567890".
const RFC_SECRET: &[u8] = b"12345678901234567890";

fn rfc_secret() -> Secret {
    Secret::from_bytes(RFC_SECRET).unwrap_or_else(|error| panic!("{error}"))
}

#[test]
fn codes_match_the_rfc_6238_test_vectors() {
    let secret = rfc_secret();
    // The RFC lists eight digits; six digits are the value modulo 10^6.
    for (time, eight) in [
        (59_u64, 94_287_082_u32),
        (1_111_111_109, 7_081_804),
        (1_111_111_111, 14_050_471),
        (1_234_567_890, 89_005_924),
        (2_000_000_000, 69_279_037),
        (20_000_000_000, 65_353_130),
    ] {
        assert_eq!(secret.code(step_at(time)), eight % 1_000_000, "time {time}");
    }
}

#[test]
fn codes_match_the_rfc_4226_test_vectors() {
    let secret = rfc_secret();
    let expected = [
        755_224, 287_082, 359_152, 969_429, 338_314, 254_676, 287_922, 162_583, 399_871, 520_489,
    ];
    for (counter, code) in expected.into_iter().enumerate() {
        assert_eq!(secret.code(counter as u64), code, "counter {counter}");
    }
}

#[test]
fn base32_round_trips_and_reads_what_apps_show() {
    let secret = rfc_secret();
    assert_eq!(secret.to_base32(), "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ");
    assert_eq!(
        Secret::from_base32("gezd gnbv gy3t qojq gezd gnbv gy3t qojq"),
        Ok(secret.clone())
    );
    assert_eq!(Secret::from_base32("GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ===="), Ok(secret));
    let odd = Secret::from_bytes(&[0xff; 17]).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(odd.to_base32(), format!("{}Q", "7".repeat(27)));
    assert_eq!(Secret::from_base32(&odd.to_base32()), Ok(odd));
    assert_eq!(Secret::from_base32("GEZDGNBVGY3TQOJ1"), Err(FactorError::NotBase32));
    assert_eq!(Secret::from_base32("GEZDGNBV"), Err(FactorError::ShortSecret));
}

#[test]
fn secrets_shorter_than_128_bits_are_refused_and_never_shown_in_debug() {
    assert_eq!(Secret::from_bytes(&[1; 15]), Err(FactorError::ShortSecret));
    assert!(Secret::from_bytes(&[1; 16]).is_ok());
    assert_eq!(format!("{:?}", rfc_secret()), "Secret(..)");
}

#[test]
fn a_code_is_accepted_one_step_around_now_and_only_once() {
    let secret = rfc_secret();
    let now = 1_111_111_111;
    let step = step_at(now);
    let code = |step: u64| format!("{:06}", secret.code(step));
    assert_eq!(verify(&secret, &code(step), now, None), Ok(step));
    assert_eq!(verify(&secret, &code(step - 1), now, None), Ok(step - 1));
    assert_eq!(verify(&secret, &code(step + 1), now, None), Ok(step + 1));
    assert_eq!(verify(&secret, &code(step - 2), now, None), Err(FactorError::Wrong));
    assert_eq!(verify(&secret, &code(step + 2), now, None), Err(FactorError::Wrong));
    assert_eq!(
        verify(&secret, &code(step), now, Some(step)),
        Err(FactorError::Replayed)
    );
    assert_eq!(
        verify(&secret, &code(step - 1), now, Some(step - 1)),
        Err(FactorError::Replayed)
    );
    assert_eq!(verify(&secret, &code(step), now, Some(step - 1)), Ok(step));
}

#[test]
fn the_code_is_six_digits_spaces_allowed() {
    let secret = rfc_secret();
    let now = 59;
    assert_eq!(verify(&secret, "287 082", now, None), Ok(1));
    for bad in ["", "28708", "2870822", "28708a", "+28708", "２８７０８２"] {
        assert_eq!(verify(&secret, bad, now, None), Err(FactorError::Malformed), "{bad}");
    }
}

#[test]
fn the_first_steps_do_not_underflow() {
    let secret = rfc_secret();
    assert_eq!(verify(&secret, &format!("{:06}", secret.code(0)), 0, None), Ok(0));
    assert_eq!(verify(&secret, &format!("{:06}", secret.code(1)), 0, None), Ok(1));
}

#[test]
fn the_otpauth_address_names_issuer_account_and_parameters() {
    assert_eq!(
        rfc_secret().otpauth_uri("ULB ERP V3", "anna@example.test"),
        "otpauth://totp/ULB%20ERP%20V3:anna@example.test?secret=GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ\
         &issuer=ULB%20ERP%20V3&algorithm=SHA1&digits=6&period=30"
    );
    assert!(rfc_secret().otpauth_uri("a&b", "x:y").contains("totp/a%26b:x%3Ay?"));
}

// --- Access

#[test]
fn path_kinds() {
    for (path, kind) in [
        ("/up", PathKind::Health),
        ("/up/x", PathKind::Page),
        ("/login", PathKind::SignIn),
        ("/logout", PathKind::SignIn),
        ("/auth/oidc/callback", PathKind::SignIn),
        ("/build/assets/app.js", PathKind::SignIn),
        ("/favicon.ico", PathKind::SignIn),
        ("/csp-reports", PathKind::SignIn),
        ("/loginx", PathKind::Page),
        (FACTOR_PATH, PathKind::Factor),
        ("/zone/second-factor/x", PathKind::Factor),
        ("/zone/second-factorx", PathKind::Page),
        ("/api", PathKind::Api),
        ("/api/org/units", PathKind::Api),
        ("/mcp", PathKind::Api),
        ("/apix", PathKind::Page),
        ("/", PathKind::Page),
        ("/spaces/1", PathKind::Page),
    ] {
        assert_eq!(PathKind::of(path), kind, "{path}");
    }
}

const KINDS: [PathKind; 5] = [
    PathKind::Health,
    PathKind::SignIn,
    PathKind::Factor,
    PathKind::Api,
    PathKind::Page,
];

fn visit(ip_allowed: bool, signed_in: bool, factor_passed: bool, path: PathKind) -> Visit {
    Visit {
        ip_allowed,
        visitor: if signed_in { Visitor::Admitted } else { Visitor::Guest },
        factor_passed,
        path,
    }
}

#[test]
fn zone_n_lets_everything_pass() {
    for path in KINDS {
        for bits in 0..16 {
            let mut visit = visit(bits & 1 == 1, bits & 2 == 2, bits & 4 == 4, path);
            if bits & 8 == 8 {
                visit.visitor = Visitor::WithoutRight;
            }
            assert_eq!(access(Zone::N, visit), Access::Pass);
        }
    }
}

#[test]
fn zone_v3_refuses_every_address_outside_its_networks_but_the_health_check() {
    for path in KINDS {
        for (signed_in, factor) in [(false, false), (true, false), (true, true)] {
            let expected = if path == PathKind::Health {
                Access::Pass
            } else {
                Access::Refuse
            };
            assert_eq!(
                access(Zone::V3, visit(false, signed_in, factor, path)),
                expected,
                "{path:?}"
            );
        }
    }
}

#[test]
fn zone_v3_asks_the_second_factor_once_signed_in() {
    let v3 = |signed_in, factor, path| access(Zone::V3, visit(true, signed_in, factor, path));
    for path in KINDS {
        assert_eq!(v3(false, false, path), Access::Pass, "guest {path:?}");
        assert_eq!(v3(true, true, path), Access::Pass, "passed {path:?}");
    }
    assert_eq!(v3(true, false, PathKind::Page), Access::AskFactor);
    assert_eq!(v3(true, false, PathKind::Api), Access::Refuse);
    assert_eq!(v3(true, false, PathKind::Factor), Access::Pass);
    assert_eq!(v3(true, false, PathKind::SignIn), Access::Pass);
    assert_eq!(v3(true, false, PathKind::Health), Access::Pass);
}

#[test]
fn zone_v3_refuses_outside_addresses_whether_admitted_or_not() {
    for path in KINDS {
        let not_admitted = Visit {
            visitor: Visitor::WithoutRight,
            ..visit(false, true, true, path)
        };
        let expected = if path == PathKind::Health {
            Access::Pass
        } else {
            Access::Refuse
        };
        assert_eq!(access(Zone::V3, not_admitted), expected, "{path:?}");
    }
}

#[test]
fn zone_v3_lets_a_person_without_the_right_only_sign_out() {
    for factor in [false, true] {
        let v3 = |path| {
            access(
                Zone::V3,
                Visit {
                    visitor: Visitor::WithoutRight,
                    ..visit(true, true, factor, path)
                },
            )
        };
        assert_eq!(v3(PathKind::Page), Access::AskFactor, "factor {factor}");
        assert_eq!(v3(PathKind::Api), Access::Refuse, "factor {factor}");
        assert_eq!(v3(PathKind::Factor), Access::Pass, "factor {factor}");
        assert_eq!(v3(PathKind::SignIn), Access::Pass, "factor {factor}");
        assert_eq!(v3(PathKind::Health), Access::Pass, "factor {factor}");
    }
    for path in KINDS {
        assert_eq!(
            access(Zone::V3, visit(true, false, true, path)),
            Access::Pass,
            "guest {path:?}"
        );
    }
}

// --- Admission (#158)

mod admission {
    use std::collections::BTreeSet;

    use super::super::{ENTER_V3, may_enter_v3};
    use crate::org::roles::{Actor, Grant};
    use crate::org::{Kind, OrgTree, Unit, UnitId};

    const ROOT: UnitId = 1;
    const TEAM: UnitId = 2;
    const INSTITUTE: UnitId = 3;
    const INSTITUTE_TEAM: UnitId = 4;

    fn tree() -> OrgTree {
        let kind = |key: &str, isolated| Kind {
            key: key.into(),
            label: key.into(),
            isolated,
            owns_services: false,
        };
        let unit = |id, parent, kind: &str| Unit {
            id,
            parent,
            kind: kind.into(),
        };
        OrgTree::new(
            vec![kind("root", false), kind("team", false), kind("institute", true)],
            vec![
                unit(ROOT, None, "root"),
                unit(TEAM, Some(ROOT), "team"),
                unit(INSTITUTE, Some(ROOT), "institute"),
                unit(INSTITUTE_TEAM, Some(INSTITUTE), "team"),
            ],
            Vec::new(),
        )
        .unwrap()
    }

    fn grant(owner: UnitId, scope: UnitId, keys: &[&str]) -> Grant {
        Grant {
            scope,
            owner,
            permissions: keys.iter().map(|key| (*key).to_owned()).collect::<BTreeSet<_>>(),
        }
    }

    fn actor(units: &[UnitId], grants: Vec<Grant>) -> Actor {
        Actor {
            units: units.to_vec(),
            grants,
        }
    }

    #[test]
    fn the_key_is_named_as_the_issue_says() {
        assert_eq!(ENTER_V3, "zones.v3.enter");
        assert!(crate::org::roles::permission_key_is_valid(ENTER_V3));
    }

    #[test]
    fn a_root_role_with_the_key_admits_for_any_scope_the_person_reaches() {
        let tree = tree();
        for (units, scope) in [(ROOT, ROOT), (TEAM, TEAM), (INSTITUTE_TEAM, INSTITUTE)] {
            let holder = actor(&[units], vec![grant(ROOT, scope, &[ENTER_V3])]);
            assert!(may_enter_v3(&holder, &tree), "scope {scope}");
        }
    }

    #[test]
    fn nobody_else_is_admitted() {
        let tree = tree();
        let cases = [
            ("no roles", actor(&[ROOT], Vec::new())),
            (
                "other keys",
                actor(&[ROOT], vec![grant(ROOT, ROOT, &["org.people.view"])]),
            ),
            (
                "no longer a member of the scope",
                actor(&[TEAM], vec![grant(ROOT, INSTITUTE, &[ENTER_V3])]),
            ),
            (
                "role of an institute, not of the root",
                actor(&[INSTITUTE], vec![grant(INSTITUTE, INSTITUTE, &[ENTER_V3])]),
            ),
            (
                "key only in an institute's role, a root role without it",
                actor(
                    &[INSTITUTE],
                    vec![
                        grant(ROOT, INSTITUTE, &["org.people.view"]),
                        grant(INSTITUTE, INSTITUTE, &[ENTER_V3]),
                    ],
                ),
            ),
        ];
        for (case, person) in cases {
            assert!(!may_enter_v3(&person, &tree), "{case}");
        }
        let empty = OrgTree::new(Vec::new(), Vec::new(), Vec::new()).unwrap();
        assert!(!may_enter_v3(
            &actor(&[ROOT], vec![grant(ROOT, ROOT, &[ENTER_V3])]),
            &empty
        ));
    }
}

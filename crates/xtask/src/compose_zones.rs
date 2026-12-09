//! `cargo xtask compose-zones <config.json>` on
//! `docker compose --profile demo --profile v3 config --format json`: the
//! two zones of the single-host setup stay apart (SEC-02, SEC-03, Z5 and
//! Z11 in `okf/architecture/zones.md`).
//!
//! Every service, network and named volume carries the label `ulb.zone`
//! (`n` or `v3`). The findings:
//!
//! * a service, network or volume without a known zone;
//! * a service on a network, or with a volume, of the other zone, or with a
//!   `network_mode` other than `none` (host or another container's network
//!   would bypass the separation);
//! * a host directory mounted in both zones;
//! * an image of our build (`build`) used in both zones, or a V3 build
//!   without `FEATURES=zone-v3`, or an N build with it;
//! * a published port on a service that is not a proxy (`ulb.role: proxy`);
//! * a proxy without a fixed `ipv4_address`;
//! * a networked service of our build whose `TRUSTED_PROXIES` is not
//!   exactly the addresses of its zone's proxies.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

/// The zone label.
pub const ZONE: &str = "ulb.zone";
/// The role label; `proxy` may publish ports.
pub const ROLE: &str = "ulb.role";
const ZONES: [&str; 2] = ["n", "v3"];
const V3_FEATURE: &str = "zone-v3";

fn label<'a>(item: &'a Value, name: &str) -> Option<&'a str> {
    item.pointer(&format!("/labels/{}", name.replace('/', "~1")))
        .and_then(Value::as_str)
}

fn zone_of(item: &Value) -> Option<&str> {
    label(item, ZONE).filter(|zone| ZONES.contains(zone))
}

fn sorted(map: Option<&Value>) -> Vec<(&String, &Value)> {
    let mut entries: Vec<_> = map
        .and_then(Value::as_object)
        .map(|map| map.iter().collect())
        .unwrap_or_default();
    entries.sort_by_key(|(name, _)| name.as_str());
    entries
}

/// The zones of the top-level `networks` or `volumes`; findings for those
/// without one.
fn zones_of(config: &Value, kind: &str, problems: &mut Vec<String>) -> BTreeMap<String, String> {
    let mut zones = BTreeMap::new();
    for (name, item) in sorted(config.get(kind)) {
        match zone_of(item) {
            Some(zone) => {
                zones.insert(name.clone(), zone.to_owned());
            }
            None => problems.push(format!("{kind} `{name}` has no label `{ZONE}` (n or v3)")),
        }
    }
    zones
}

/// The addresses in `TRUSTED_PROXIES`, as written.
fn trusted(service: &Value) -> Option<BTreeSet<String>> {
    let text = service.pointer("/environment/TRUSTED_PROXIES")?.as_str()?;
    Some(
        text.split([',', ' '])
            .filter(|entry| !entry.is_empty())
            .map(str::to_owned)
            .collect(),
    )
}

fn features(service: &Value) -> String {
    service
        .pointer("/build/args/FEATURES")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

/// Findings on one service against the zones of networks and volumes.
fn check_service(
    name: &str,
    service: &Value,
    zone: &str,
    networks: &BTreeMap<String, String>,
    volumes: &BTreeMap<String, String>,
    problems: &mut Vec<String>,
) {
    for (network, _) in sorted(service.get("networks")) {
        if networks.get(network).is_some_and(|other| other != zone) {
            problems.push(format!(
                "service `{name}` (zone {zone}) is on network `{network}` of another zone"
            ));
        }
    }
    if let Some(mode) = service.get("network_mode").and_then(Value::as_str)
        && mode != "none"
    {
        problems.push(format!(
            "service `{name}` uses network_mode `{mode}`; only `none` keeps the zones apart"
        ));
    }
    for mount in service.get("volumes").and_then(Value::as_array).into_iter().flatten() {
        let source = mount.get("source").and_then(Value::as_str).unwrap_or_default();
        if mount.get("type").and_then(Value::as_str) == Some("volume")
            && volumes.get(source).is_some_and(|other| other != zone)
        {
            problems.push(format!(
                "service `{name}` (zone {zone}) mounts volume `{source}` of another zone"
            ));
        }
    }
    if service.get("build").is_some() {
        let v3 = features(service).split([',', ' ']).any(|feature| feature == V3_FEATURE);
        if v3 != (zone == "v3") {
            problems.push(format!(
                "service `{name}` (zone {zone}) is built {} `FEATURES={V3_FEATURE}`",
                if v3 { "with" } else { "without" }
            ));
        }
    }
    let ports = service
        .get("ports")
        .and_then(Value::as_array)
        .is_some_and(|ports| !ports.is_empty());
    if ports && label(service, ROLE) != Some("proxy") {
        problems.push(format!(
            "service `{name}` publishes a port; only a proxy (`{ROLE}: proxy`) does"
        ));
    }
}

/// The fixed addresses of the proxies per zone; findings for a proxy
/// without one.
fn proxies(services: &[(&String, &Value)], problems: &mut Vec<String>) -> BTreeMap<String, BTreeSet<String>> {
    let mut addresses: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name, service) in services {
        if label(service, ROLE) != Some("proxy") {
            continue;
        }
        let fixed: Vec<String> = sorted(service.get("networks"))
            .into_iter()
            .filter_map(|(_, network)| network.get("ipv4_address").and_then(Value::as_str))
            .map(str::to_owned)
            .collect();
        if fixed.is_empty() {
            problems.push(format!(
                "proxy `{name}` has no fixed `ipv4_address`, so no app can trust exactly it"
            ));
        }
        if let Some(zone) = zone_of(service) {
            addresses.entry(zone.to_owned()).or_default().extend(fixed);
        }
    }
    addresses
}

/// Every finding; empty when the zones stay apart.
#[must_use]
pub fn check(config: &Value) -> Vec<String> {
    let mut problems = Vec::new();
    let services = sorted(config.get("services"));
    if services.is_empty() {
        return vec!["config has no `services`".to_owned()];
    }
    let networks = zones_of(config, "networks", &mut problems);
    let volumes = zones_of(config, "volumes", &mut problems);
    let proxies = proxies(&services, &mut problems);
    let mut images: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut binds: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name, service) in &services {
        let Some(zone) = zone_of(service) else {
            problems.push(format!("service `{name}` has no label `{ZONE}` (n or v3)"));
            continue;
        };
        check_service(name, service, zone, &networks, &volumes, &mut problems);
        if service.get("build").is_some()
            && let Some(image) = service.get("image").and_then(Value::as_str)
        {
            images.entry(image.to_owned()).or_default().insert(zone.to_owned());
        }
        for mount in service.get("volumes").and_then(Value::as_array).into_iter().flatten() {
            if mount.get("type").and_then(Value::as_str) == Some("bind")
                && let Some(source) = mount.get("source").and_then(Value::as_str)
            {
                binds.entry(source.to_owned()).or_default().insert(zone.to_owned());
            }
        }
        let networked = service.get("network_mode").and_then(Value::as_str) != Some("none");
        if service.get("build").is_some() && networked {
            let expected = proxies.get(zone).cloned().unwrap_or_default();
            let actual = trusted(service).unwrap_or_default();
            if actual != expected {
                problems.push(format!(
                    "service `{name}` trusts proxies {actual:?}; zone {zone}'s proxies are {expected:?} (TRUSTED_PROXIES)"
                ));
            }
        }
    }
    for (image, zones) in images.iter().filter(|(_, zones)| zones.len() > 1) {
        problems.push(format!(
            "image `{image}` is built for both zones {zones:?}; give zone V3 its own"
        ));
    }
    for (source, _) in binds.iter().filter(|(_, zones)| zones.len() > 1) {
        problems.push(format!("host directory `{source}` is mounted in both zones"));
    }
    problems
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// A trimmed `docker compose config --format json` of both zones.
    fn config() -> Value {
        let app = |zone: &str, image: &str, features: &str, network: &str, volume: &str, proxy: &str| {
            json!({
                "image": image,
                "build": { "context": ".", "args": { "FEATURES": features } },
                "labels": { "ulb.zone": zone },
                "environment": { "TRUSTED_PROXIES": proxy },
                "networks": { network: null },
                "volumes": [{ "type": "volume", "source": volume, "target": "/run/ulb-secrets" }]
            })
        };
        let proxy = |zone: &str, network: &str, address: &str| {
            json!({
                "image": "caddy",
                "labels": { "ulb.zone": zone, "ulb.role": "proxy" },
                "ports": [{ "target": 8080, "published": "8000" }],
                "networks": { network: { "ipv4_address": address } }
            })
        };
        json!({
            "services": {
                "app": app("n", "ulb:local", "", "default", "secrets", "172.30.230.10"),
                "app-v3": app("v3", "ulb-v3:local", "zone-v3", "zone-v3", "secrets-v3", "172.30.231.10"),
                "secrets-v3": {
                    "image": "ulb-v3:local", "build": { "args": { "FEATURES": "zone-v3" } },
                    "labels": { "ulb.zone": "v3" }, "network_mode": "none",
                    "volumes": [{ "type": "volume", "source": "secrets-v3", "target": "/run" }]
                },
                "db-v3": {
                    "image": "postgres", "labels": { "ulb.zone": "v3" }, "networks": { "zone-v3": null },
                    "volumes": [{ "type": "volume", "source": "db-v3", "target": "/var/lib/postgresql" }]
                },
                "proxy": proxy("n", "default", "172.30.230.10"),
                "proxy-v3": proxy("v3", "zone-v3", "172.30.231.10")
            },
            "networks": {
                "default": { "labels": { "ulb.zone": "n" } },
                "zone-v3": { "labels": { "ulb.zone": "v3" } }
            },
            "volumes": {
                "secrets": { "labels": { "ulb.zone": "n" } },
                "secrets-v3": { "labels": { "ulb.zone": "v3" } },
                "db-v3": { "labels": { "ulb.zone": "v3" } }
            }
        })
    }

    #[test]
    fn separated_zones_pass() {
        assert_eq!(check(&config()), Vec::<String>::new());
    }

    fn with(change: impl FnOnce(&mut Value)) -> Vec<String> {
        let mut config = config();
        change(&mut config);
        check(&config)
    }

    #[test]
    fn a_v3_service_on_the_n_network_or_volume_fails() {
        assert_eq!(
            with(|c| c["services"]["db-v3"]["networks"] = json!({ "default": null, "zone-v3": null })),
            vec!["service `db-v3` (zone v3) is on network `default` of another zone"]
        );
        assert_eq!(
            with(|c| c["services"]["db-v3"]["volumes"][0]["source"] = json!("secrets")),
            vec!["service `db-v3` (zone v3) mounts volume `secrets` of another zone"]
        );
    }

    #[test]
    fn host_networking_and_shared_host_directories_fail() {
        assert_eq!(
            with(|c| c["services"]["db-v3"]["network_mode"] = json!("host")),
            vec!["service `db-v3` uses network_mode `host`; only `none` keeps the zones apart"]
        );
        let bind = json!({ "type": "bind", "source": "/srv/files", "target": "/files" });
        assert_eq!(
            with(|c| {
                c["services"]["db-v3"]["volumes"] = json!([bind.clone()]);
                c["services"]["proxy"]["volumes"] = json!([bind]);
            }),
            vec!["host directory `/srv/files` is mounted in both zones"]
        );
    }

    #[test]
    fn missing_or_unknown_zone_labels_fail() {
        assert_eq!(
            with(|c| {
                c["services"]["db-v3"]["labels"] = json!({ "ulb.zone": "v2" });
                c["networks"]["zone-v3"]["labels"] = json!({});
                c["volumes"]["db-v3"] = json!({});
            }),
            vec![
                "networks `zone-v3` has no label `ulb.zone` (n or v3)",
                "volumes `db-v3` has no label `ulb.zone` (n or v3)",
                "service `db-v3` has no label `ulb.zone` (n or v3)",
            ]
        );
    }

    #[test]
    fn builds_and_images_belong_to_one_zone() {
        assert_eq!(
            with(|c| c["services"]["app-v3"]["build"]["args"]["FEATURES"] = json!("")),
            vec!["service `app-v3` (zone v3) is built without `FEATURES=zone-v3`"]
        );
        assert_eq!(
            with(|c| c["services"]["app"]["build"]["args"]["FEATURES"] = json!("zone-v3")),
            vec!["service `app` (zone n) is built with `FEATURES=zone-v3`"]
        );
        assert_eq!(
            with(|c| c["services"]["app-v3"]["image"] = json!("ulb:local")),
            vec!["image `ulb:local` is built for both zones {\"n\", \"v3\"}; give zone V3 its own"]
        );
    }

    #[test]
    fn only_proxies_publish_ports_and_each_has_a_fixed_address() {
        assert_eq!(
            with(|c| c["services"]["db-v3"]["ports"] = json!([{ "target": 5432 }])),
            vec!["service `db-v3` publishes a port; only a proxy (`ulb.role: proxy`) does"]
        );
        let problems = with(|c| c["services"]["proxy-v3"]["networks"]["zone-v3"] = json!(null));
        assert_eq!(
            problems,
            vec![
                "proxy `proxy-v3` has no fixed `ipv4_address`, so no app can trust exactly it",
                "service `app-v3` trusts proxies {\"172.30.231.10\"}; zone v3's proxies are {} (TRUSTED_PROXIES)",
            ]
        );
    }

    #[test]
    fn apps_trust_exactly_their_zones_proxy() {
        for wrong in ["172.30.231.0/24", "172.30.230.10", "*", "172.30.231.10 172.30.231.11"] {
            let problems = with(|c| c["services"]["app-v3"]["environment"]["TRUSTED_PROXIES"] = json!(wrong));
            assert_eq!(problems.len(), 1, "{wrong}: {problems:?}");
            assert!(
                problems[0].starts_with("service `app-v3` trusts proxies"),
                "{problems:?}"
            );
        }
        let missing = with(|c| c["services"]["app"]["environment"] = json!({}));
        assert_eq!(
            missing,
            vec!["service `app` trusts proxies {}; zone n's proxies are {\"172.30.230.10\"} (TRUSTED_PROXIES)"]
        );
        // A job without network needs no proxy setting.
        assert_eq!(with(|c| c["services"]["secrets-v3"]["environment"] = json!({})), Vec::<String>::new());
    }

    #[test]
    fn config_without_services_fails() {
        assert_eq!(check(&json!({})), vec!["config has no `services`"]);
    }
}

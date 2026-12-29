// codechi:test zut
// fixture_parity.rs — fixture parity and the Keychain literal pin.
//
// `Fixtures/product_identity.json` is the shared fixture both ports read. The
// hand-maintained list of constants is `listed()` in `fixture_parity_table.rs`.
// `tests/integration/fixture_parity_list.rs` checks the list's completeness
// against the crate's declared `pub const`s, in both directions.

use moot_product_identity::*;
use serde_json::Value;
use std::collections::BTreeMap;

use crate::fixture_parity_table::listed;

/// The shared fixture at `Fixtures/product_identity.json` in the package root,
/// one directory above this crate.
fn fixture() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../Fixtures/product_identity.json");
    let text = std::fs::read_to_string(path).expect("shared fixture beside the Swift library");
    serde_json::from_str(&text).expect("fixture is JSON")
}

/// Flatten the fixture to `a.b.c` -> string leaves.
fn leaves(value: &Value, prefix: &str, out: &mut BTreeMap<String, String>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                let path = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
                leaves(child, &path, out);
            }
        }
        Value::String(s) => {
            out.insert(prefix.to_string(), s.clone());
        }
        other => panic!("fixture leaf {prefix} is not a string: {other}"),
    }
}

/// Fixture path -> value, the view the leaf-by-leaf comparison uses.
fn constants() -> BTreeMap<&'static str, &'static str> {
    listed().into_iter().map(|(path, entry)| (path, entry.value)).collect()
}

#[test]
fn every_constant_matches_its_fixture_leaf_and_every_leaf_is_mirrored() {
    let mut expected = BTreeMap::new();
    leaves(&fixture(), "", &mut expected);
    let actual = constants();
    for (path, value) in &expected {
        let mirrored = actual.get(path.as_str()).unwrap_or_else(|| panic!("fixture leaf {path} has no Rust constant"));
        assert_eq!(mirrored, value, "{path}");
    }
    for path in actual.keys() {
        assert!(expected.contains_key(*path), "Rust constant {path} is not in the fixture");
    }
    assert_eq!(expected.len(), actual.len());
}

/// Where the product repository publishes release assets.
const RELEASES_PREFIX: &str = "https://github.com/codedaptive/mootx01-ce/releases/download/";

/// Returns the I-2 rule names broken by a dotted fixture path and value, in twin order.
fn normalisation_violations(path: &str, value: &str) -> Vec<&'static str> {
    let mut violations = Vec::new();
    let rooted = |candidate: &str| {
        [PRODUCT_ROOT, VENDOR_ROOT]
            .into_iter()
            .any(|root| candidate == root || candidate.starts_with(&format!("{root}.")))
    };
    let word = PRODUCT_ROOT.rsplit('.').next().expect("product root last label");

    if !path.starts_with("preferences.") && value != value.to_lowercase() {
        violations.push("lowercase");
    }
    match path {
        path if path.starts_with("settings.") => {
            if !value.starts_with(RELEASES_PREFIX) {
                violations.push("releaseURL");
            }
        }
        "storage.applicationSupportFolder" | "storage.latticeFolder" => {
            if !rooted(value) {
                violations.push("rootNamedFolder");
            }
        }
        path if path.starts_with("storage.") => {
            if value.contains('/') {
                violations.push("storageName");
            }
        }
        "services.bonjourServiceType" | "services.federationBonjourServiceType" => {
            let is_service_type = value == format!("_{word}._tcp")
                || value
                    .strip_prefix(&format!("_{word}-"))
                    .and_then(|suffix| suffix.strip_suffix("._tcp"))
                    .is_some_and(|suffix| {
                        !suffix.is_empty()
                            && suffix.bytes().all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
                    });
            if !is_service_type {
                violations.push("bonjourType");
            }
        }
        "services.urlScheme" => {
            if value != word {
                violations.push("urlScheme");
            }
        }
        _ => {
            if !rooted(value.strip_prefix("group.").unwrap_or(value)) {
                violations.push("rootContinuation");
            }
        }
    }
    violations
}

#[test]
fn every_value_is_normalised_under_a_root() {
    let violations: Vec<_> = constants()
        .into_iter()
        .filter_map(|(path, value)| {
            let rules = normalisation_violations(path, value);
            (!rules.is_empty()).then(|| format!("{path} = {value}: {}", rules.join(", ")))
        })
        .collect();
    assert!(violations.is_empty(), "normalisation violations:\n{}", violations.join("\n"));
}

#[test]
fn normalisation_rule_rejects_each_broken_form() {
    let cases: &[(&str, &str, &[&str])] = &[
        ("queues.lanDiscovery", "com.mootx01.LanDiscovery", &["lowercase"]),
        ("services.daemonLabel", "com.mootx01x.daemon", &["rootContinuation"]),
        ("storage.latticeFolder", "mootx01-lattice", &["rootNamedFolder"]),
        ("services.bonjourServiceType", "mootx01", &["bonjourType"]),
        ("services.urlScheme", "_mootx01._tcp", &["urlScheme"]),
        ("storage.catalogFile", "a/b", &["storageName"]),
        ("settings.defaultModelsReleaseCatalogURL", "https://example.com/catalog.json", &["releaseURL"]),
        ("preferences.gatewayIsAdvancedMode", "com.mootx01.gateway.isAdvancedMode", &[]),
        ("apple.appGroup", "group.com.codedaptive.mootx01", &[]),
        ("services.federationBonjourServiceType", "_mootx01-fed._tcp", &[]),
        ("services.urlScheme", "mootx01", &[]),
    ];
    for &(path, value, expected) in cases {
        assert_eq!(normalisation_violations(path, value).as_slice(), expected, "{path} = {value}");
    }
}

#[test]
fn every_reverse_domain_fixture_value_is_hyphen_free() {
    let fixture = fixture();
    let product_root = fixture["productRoot"].as_str().expect("product root");
    let vendor_root = fixture["vendorRoot"].as_str().expect("vendor root");
    let rooted = |value: &str, root: &str| value == root || value.starts_with(&format!("{root}."));
    let mut values = BTreeMap::new();
    leaves(&fixture, "", &mut values);
    let mut violations = Vec::new();
    for (path, value) in values {
        // Only stored vendor Keychain identifiers retain their historical spelling.
        if path.starts_with("keychain.") && rooted(&value, vendor_root) {
            continue;
        }
        let bare = value.strip_prefix("group.").unwrap_or(&value);
        if (rooted(bare, product_root) || rooted(bare, vendor_root)) && value.contains('-') {
            violations.push(path);
        }
    }
    violations.sort();
    assert!(violations.is_empty(), "hyphenated reverse-domain fixture paths: {violations:#?}");
}

#[test]
fn logging_category_is_module_or_module_dot_topic() {
    assert_eq!(logging::category("GeniusLocusKit", None), "GeniusLocusKit");
    assert_eq!(logging::category("LocusKit", None), "LocusKit");
    assert_eq!(logging::category("LocusKit", Some("")), "LocusKit");
    assert_eq!(logging::category("ConvergenceKit", Some("Sync")), "ConvergenceKit.Sync");
    assert_eq!(keychain::sync_tier_service("2"), "com.codedaptive.mootx01.sync-tier.2");
}

#[test]
fn configuration_directory_follows_the_platform_rule() {
    let home = std::path::PathBuf::from(if cfg!(windows) { r"C:\Users\moot" } else { "/home/moot" });
    let unset = |_: &str| None;
    let set = |name: &str| {
        Some(match name {
            "XDG_DATA_HOME" => "/data/xdg".to_string(),
            "LOCALAPPDATA" => r"D:\Local".to_string(),
            _ => unreachable!(),
        })
    };
    let default_dir = storage::configuration_directory_from(home.clone(), unset);
    let variable_dir = storage::configuration_directory_from(home.clone(), set);
    if cfg!(target_os = "windows") {
        assert_eq!(default_dir, home.join("AppData").join("Local").join("com.mootx01.ce"));
        assert_eq!(variable_dir, std::path::PathBuf::from(r"D:\Local\com.mootx01.ce"));
    } else {
        assert_eq!(default_dir, home.join(".local").join("share").join("mootx01"));
        assert_eq!(variable_dir, std::path::PathBuf::from("/data/xdg/mootx01"));
    }
    assert_eq!(storage::configuration_directory().file_name().unwrap().to_str().unwrap(),
               if cfg!(windows) { "com.mootx01.ce" } else { "mootx01" });
}

/// SPEC I-5 holds these vendor-root Keychain values stable because existing items
/// are keyed by them. Fixture parity alone would pass if both values and fixture
/// changed together, so pin the literals themselves.
#[test]
fn keychain_strings_are_pinned_to_their_literals() {
    assert_eq!(keychain::ESTATE_KEY_SERVICE, "com.codedaptive.mootx01");
    assert_eq!(keychain::SHARED_ACCESS_GROUP, "com.codedaptive.mootx01.shared");
}

// codechi:test rit
// Grant signing-token vectors (R-22), shared with the Swift suite
// (`GrantSigningTokenVectorTests.swift`) through
// `Tests/Fixtures/grant_signing_tokens.json`.
//
// The signing token is the cross-port contract: it carries `issuedAt`, the
// `until:` instant and the decay `start:` as Apple reference-date seconds
// (2001-01-01 UTC). Each case's instants are ISO-8601 text read the way the
// grant store reads them (`timestamp::parse_iso8601`, then milliseconds / 1000
// as Unix seconds), so the test covers the conversion a stored grant takes on
// its way to verification.
//
// Three checks per case:
//   1. the Rust payload equals the fixture payload byte for byte;
//   2. the Swift-made signature in the fixture verifies over the Rust payload,
//      and so does the Rust-made one;
//   3. Rust signs its own payload with the fixture key and gets the fixture's
//      Rust signature (Ed25519 is deterministic), which proves the bytes Rust
//      signs are the bytes Swift verifies.

use convergence_kit::{verify_signature, LocalIdentity};
use genius_locus_kit::{CustodyMode, DecayPolicy, DriftRate, Grant, GrantLifetime, GrantScope, ReSharePermission};
use persistence_kit::timestamp::parse_iso8601;
use serde_json::Value;
use std::path::PathBuf;
use uuid::Uuid;

fn fixture() -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Tests/Fixtures/grant_signing_tokens.json");
    let text = std::fs::read_to_string(&path).expect("grant signing-token fixture is readable");
    serde_json::from_str(&text).expect("grant signing-token fixture is valid JSON")
}

fn unhex(s: &str) -> Vec<u8> {
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).expect("hex byte")).collect()
}

/// ISO-8601 text to the Unix seconds the grant subsystem holds, by the grant
/// store's own path (epoch milliseconds from the PersistenceKit codec / 1000).
fn unix_secs(iso: &str) -> f64 {
    parse_iso8601(iso).unwrap_or_else(|| panic!("fixture instant {iso} parses")) as f64 / 1000.0
}

fn str_field<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or_else(|| panic!("fixture field {key} is a string"))
}

fn scope(v: &Value) -> GrantScope {
    match str_field(v, "kind") {
        "wholeEstate" => GrantScope::WholeEstate,
        "wing" => GrantScope::Wing(str_field(v, "value").to_string()),
        "room" => GrantScope::Room(str_field(v, "value").to_string()),
        "lattice" => GrantScope::LatticeSubtree { udc_code: str_field(v, "value").to_string() },
        "row" => GrantScope::SingleRow(Uuid::parse_str(str_field(v, "value")).expect("row UUID")),
        other => panic!("unknown scope kind {other}"),
    }
}

fn lifetime(v: &Value) -> GrantLifetime {
    match str_field(v, "kind") {
        "permanent" => GrantLifetime::Permanent,
        "until" => GrantLifetime::Until(unix_secs(str_field(v, "at"))),
        "decayWindow" => GrantLifetime::DecayWindow { seconds: v["seconds"].as_i64().expect("seconds") },
        other => panic!("unknown lifetime kind {other}"),
    }
}

fn custody(v: &Value) -> CustodyMode {
    match str_field(v, "kind") {
        "mediated" => CustodyMode::Mediated,
        "handedOver" => CustodyMode::HandedOver,
        // Mode 3's parameters are not in the signing token; any values do.
        "decayDerived" => CustodyMode::DecayDerived {
            threshold: 3,
            total_shares: 5,
            drift_rate: DriftRate::Moderate,
            experimental_ip_clearance_confirmed: true,
        },
        "timeAging" => CustodyMode::TimeAging(DecayPolicy {
            half_life_seconds: v["half_life_seconds"].as_i64().expect("half_life_seconds"),
            started_at: unix_secs(str_field(v, "started_at")),
            floor: v["floor"].as_i64().expect("floor"),
        }),
        other => panic!("unknown custody kind {other}"),
    }
}

fn re_share(s: &str) -> ReSharePermission {
    match s {
        "none" => ReSharePermission::None,
        "withAudit" => ReSharePermission::WithAudit,
        "free" => ReSharePermission::Free,
        other => panic!("unknown re-share permission {other}"),
    }
}

fn payload_for(root: &Value, case: &Value) -> Vec<u8> {
    Grant::canonical_payload(
        Uuid::parse_str(str_field(root, "id")).expect("grant id"),
        Uuid::parse_str(str_field(root, "grantee_estate_id")).expect("grantee id"),
        &scope(&case["scope"]),
        case["content_level"].as_i64().expect("content_level"),
        &lifetime(&case["lifetime"]),
        &custody(&case["custody"]),
        &re_share(str_field(case, "re_share")),
        case["budget"].as_f64().expect("budget"),
        unix_secs(str_field(case, "issued_at")),
    )
}

fn identity(root: &Value) -> LocalIdentity {
    let seed: [u8; 32] = unhex(str_field(root, "seed_hex")).try_into().expect("32-byte seed");
    let identity = LocalIdentity::from_secret(seed);
    assert_eq!(identity.public_key_bytes().to_vec(), unhex(str_field(root, "public_key_hex")), "fixture public key derives from the seed");
    identity
}

#[test]
fn grant_signing_token_vectors_payloads_match() {
    let root = fixture();
    for case in root["cases"].as_array().expect("cases") {
        let payload = payload_for(&root, case);
        assert_eq!(
            String::from_utf8_lossy(&payload),
            str_field(case, "payload"),
            "case {}: Rust signing payload must equal the shared vector",
            str_field(case, "name"),
        );
    }
}

#[test]
fn grant_signing_token_vectors_cross_port_signatures_verify() {
    let root = fixture();
    let public_key = unhex(str_field(&root, "public_key_hex"));
    for case in root["cases"].as_array().expect("cases") {
        let payload = payload_for(&root, case);
        for (port, key) in [("Swift", "swift_signature_hex"), ("Rust", "rust_signature_hex")] {
            assert!(
                verify_signature(&unhex(str_field(case, key)), &payload, &public_key),
                "case {}: the {port}-made signature must verify over the Rust payload",
                str_field(case, "name"),
            );
        }
    }
}

#[test]
fn grant_signing_token_vectors_own_signature_verifies() {
    let root = fixture();
    let identity = identity(&root);
    for case in root["cases"].as_array().expect("cases") {
        let signature = identity.sign(&payload_for(&root, case));
        assert_eq!(
            signature.to_vec(),
            unhex(str_field(case, "rust_signature_hex")),
            "case {}: Rust must sign exactly the vector payload",
            str_field(case, "name"),
        );
        assert!(
            verify_signature(&signature, str_field(case, "payload").as_bytes(), &identity.public_key_bytes()),
            "case {}: a Rust signature must verify over the vector payload",
            str_field(case, "name"),
        );
    }
}

// codechi:test rit
//! The shared vectors' legacy, new-form and refused cases through the column converters.
use genius_locus_kit::GrantLifetime;
use genius_locus_kit_migrations::{converted_lifetime, converted_scope};
use serde_json::Value;

use super::support::{s, vectors};

#[test]
fn every_legacy_vector_converts_to_its_vector_bytes_and_keeps_its_signing_token() {
    for v in vectors()["legacy"].as_array().unwrap() {
        let (column, json) = (s(v, "column"), s(v, "json"));
        let converted = if column == "scope_json" { converted_scope(json) } else { converted_lifetime(json) };
        assert_eq!(converted.as_deref(), Some(s(v, "converted")), "{v}");
        if let Some(token) = v.get("signing_token").and_then(Value::as_str) {
            let lifetime: GrantLifetime = serde_json::from_str(s(v, "converted")).unwrap();
            assert_eq!(lifetime.signing_token(), token, "{v}");
        }
    }
}

#[test]
fn every_new_form_vector_is_left_byte_for_byte() {
    let vectors = vectors();
    for v in vectors["scopes"].as_array().unwrap() {
        assert_eq!(converted_scope(s(v, "json")).as_deref(), Some(s(v, "json")), "{v}");
    }
    for v in vectors["lifetimes"].as_array().unwrap() {
        assert_eq!(converted_lifetime(s(v, "json")).as_deref(), Some(s(v, "json")), "{v}");
    }
}

#[test]
fn every_refused_vector_is_neither_form_and_is_not_converted() {
    for v in vectors()["refused"].as_array().unwrap() {
        let json = s(v, "json");
        let converted = if s(v, "column") == "scope_json" { converted_scope(json) } else { converted_lifetime(json) };
        assert_eq!(converted, None, "{v}");
    }
}

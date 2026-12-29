// codechi:test zit
use super::*;

fn reference(flags: i64, terms: &[&str]) -> PersistedCountsReference {
    PersistedCountsReference {
        model_id: "model".into(),
        model_version: "v1".into(),
        content_id: "content".into(),
        revision: 7,
        digest: "digest".into(),
        updated_at_millis: 1234,
        flags,
        growth_term_digests: terms.iter().map(|term| (*term).to_string()).collect(),
    }
}

#[test]
fn encode_subsumed_writes_todays_marker() {
    assert_eq!(
        reference_ext(&reference(PersistedCountsReference::FLAG_SUBSUMED, &[
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        ])),
        Some(br#"{"kind":"subsumed"}"#.to_vec())
    );
}

#[test]
fn encode_growth_writes_todays_bytes() {
    assert_eq!(
        reference_ext(&reference(0, &[
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "invalid",
        ])),
        Some(br#"{"kind":"growth","terms":["0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef","ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"]}"#.to_vec())
    );
}

#[test]
fn encode_without_valid_terms_writes_nothing() {
    assert_eq!(reference_ext(&reference(0, &[])), None);
    assert_eq!(reference_ext(&reference(0, &["invalid"])), None);
}

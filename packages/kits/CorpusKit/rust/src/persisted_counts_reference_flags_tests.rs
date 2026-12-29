// codechi:test rit
use super::*;

const TERM: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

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

fn row(ext: Option<TypedValue>) -> StorageRow {
    let mut row = StorageRow::from_pairs([
        ("model_id", TypedValue::Text("model".into())),
        ("model_version", TypedValue::Text("v1".into())),
        ("content_id", TypedValue::Text("content".into())),
        ("revision", TypedValue::Int(7)),
        ("digest", TypedValue::Text("digest".into())),
        ("updated_at", TypedValue::Timestamp(1234)),
    ]);
    if let Some(ext) = ext {
        row.values.insert("ext".into(), ext);
    }
    row
}

#[test]
fn default_flags_are_zero_and_not_subsumed() {
    for ext in [Some(TypedValue::Null), None] {
        let decoded = decode_reference(&row(ext)).unwrap();
        assert_eq!(decoded.flags, 0);
        assert!(!decoded.is_subsumed());
    }
}

#[test]
fn subsumed_bit_is_bit_zero() {
    assert_eq!(PersistedCountsReference::FLAG_SUBSUMED, 1);
}

#[test]
fn subsumed_flag_reads_true() {
    assert!(reference(1, &[]).is_subsumed());
}

#[test]
fn other_bits_do_not_read_as_subsumed() {
    assert!(!reference(2, &[]).is_subsumed());
    assert!(reference(3, &[]).is_subsumed());
}

#[test]
fn no_sign_bit_in_default() {
    for ext in [Some(TypedValue::Null), None] {
        let decoded = decode_reference(&row(ext)).unwrap();
        assert_eq!(decoded.flags & i64::MIN, 0);
    }
}

#[test]
fn decodes_todays_subsumed_row() {
    let bytes = br#"{"kind":"subsumed"}"#.to_vec();
    for ext in [TypedValue::Json(bytes.clone()), TypedValue::Blob(bytes)] {
        let decoded = decode_reference(&row(Some(ext))).unwrap();
        assert_eq!(decoded.flags, 1);
        assert!(decoded.is_subsumed());
        assert!(decoded.growth_term_digests.is_empty());
    }
}

#[test]
fn decodes_todays_growth_row() {
    let bytes = br#"{"kind":"growth","terms":["0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"]}"#.to_vec();
    for ext in [TypedValue::Json(bytes.clone()), TypedValue::Blob(bytes)] {
        let decoded = decode_reference(&row(Some(ext))).unwrap();
        assert_eq!(decoded.flags, 0);
        assert!(!decoded.is_subsumed());
        assert_eq!(decoded.growth_term_digests, vec![TERM.to_string()]);
    }
}

#[test]
fn decodes_todays_null_ext_row() {
    for ext in [Some(TypedValue::Null), None] {
        let decoded = decode_reference(&row(ext)).unwrap();
        assert_eq!(decoded.flags, 0);
        assert!(!decoded.is_subsumed());
        assert!(decoded.growth_term_digests.is_empty());
    }
}

#[test]
fn round_trip_preserves_subsumed_bit() {
    let subsumed_ext = reference_ext(&reference(1, &[])).unwrap();
    let subsumed = decode_reference(&row(Some(TypedValue::Json(subsumed_ext)))).unwrap();
    assert_eq!(subsumed.flags, 1);
    assert!(subsumed.is_subsumed());
    assert!(subsumed.growth_term_digests.is_empty());

    let growth_ext = reference_ext(&reference(0, &[TERM])).unwrap();
    let growth = decode_reference(&row(Some(TypedValue::Json(growth_ext)))).unwrap();
    assert_eq!(growth.flags, 0);
    assert!(!growth.is_subsumed());
    assert_eq!(growth.growth_term_digests, vec![TERM.to_string()]);
}

// codechi:test zit
//! Unit tests of row_key_derivation: TEXT-key derivation, UUID text, composite vectors, SHA-256.

use super::*;
use std::collections::BTreeMap;
use crate::TypedValue;

#[test]
fn parses_uuid_shaped_string_directly() {
    let id = Uuid::new_v4();
    assert_eq!(deterministic_row_key(&id.to_string()), id);
}

#[test]
fn derives_stable_uuid_from_non_uuid_string() {
    let a = deterministic_row_key("supersedes:abc:def");
    let b = deterministic_row_key("supersedes:abc:def");
    assert_eq!(a, b, "same input must derive the same UUID every time");
    assert_ne!(a, deterministic_row_key("different-string"));
}

// ── Shared vectors: conformance for the row-values → rowKey minting seam ──
//
// These exact (input, expected output) pairs are asserted identically in
// Swift's `RowKeyDerivationConformanceTests.swift::sharedVectorWidgetAlpha`
// / `sharedVectorSupersedesSlug` (PersistenceKitTests target). This is the
// conformance gate for the minting seam: raw row values go through the resolver
// in both languages and the results are compared.

#[test]
fn shared_vector_widget_alpha_matches_swift() {
    assert_eq!(
        deterministic_row_key("widget-alpha").to_string(),
        "5653f1d5-d5de-5b4f-a820-e6ba150a14e2"
    );
}

#[test]
fn shared_vector_supersedes_matches_swift() {
    assert_eq!(
        deterministic_row_key("supersedes:abc:def").to_string(),
        "6ef50667-202d-5ead-b435-0f49a7c45c0c"
    );
}

/// Encoding v1 vectors, asserted identically in the Swift port. V1/V2 and
/// V3/V4 would collide under a joined-text or untyped encoding; V5 shows an
/// absent column encodes as Null; V6 covers every tag; V7 pins the
/// timestamp clamp (out-of-range values derive the key of the bounds).
#[test]
fn composite_row_key_shared_vectors() {
    use substrate_types::{fingerprint256::Fingerprint256, hlc::HLC};
    let txt = |s: &str| TypedValue::Text(s.into());
    let ts = TypedValue::Timestamp;
    let ab = || vec!["a".to_string(), "b".to_string()];
    let uuid_value = TypedValue::Uuid(Uuid::try_parse("00112233-4455-6677-8899-aabbccddeeff").unwrap());
    let every_tag = vec![
        TypedValue::Null,
        TypedValue::Bool(true),
        TypedValue::Int(-2),
        TypedValue::Bitmap(5),
        TypedValue::Float(1.5),
        txt("é"),
        TypedValue::Blob(vec![0x00, 0xFF]),
        uuid_value,
        TypedValue::Timestamp(1_700_000_000_123),
        TypedValue::Json(b"{\"k\":1}".to_vec()),
        TypedValue::Hlc(HLC { physical_time: 1_700_000_000_123, logical_count: 7, node_id: 3 }),
        TypedValue::Fingerprint(Fingerprint256 { block0: 1, block1: 2, block2: 3, block3: 4 }),
        TypedValue::Array(vec![TypedValue::Int(1), txt("z")]),
    ];
    let c_columns: Vec<String> = (0..13).map(|i| format!("c{i:02}")).collect();
    let rows: Vec<(&str, Vec<String>, Vec<(String, TypedValue)>, &str)> = vec![
        ("V1", ab(), vec![("a".into(), txt("a:b")), ("b".into(), txt("c"))], "f034aecf-4a88-53b0-ab87-312a99011d76"),
        ("V2", ab(), vec![("a".into(), txt("a")), ("b".into(), txt("b:c"))], "7d3c3c19-8765-56ba-a329-ae829c64183d"),
        ("V3", ab(), vec![("a".into(), TypedValue::Int(1)), ("b".into(), txt("x"))], "85a52f05-7496-5151-9298-78a7e5fa6bdc"),
        ("V4", ab(), vec![("a".into(), txt("1")), ("b".into(), txt("x"))], "9fae755d-a925-57f5-a327-5aed0853fd63"),
        ("V5 absent", ab(), vec![("a".into(), txt("x"))], "f472e2de-1167-5070-aee9-e2200579ab2c"),
        ("V5 null", ab(), vec![("a".into(), txt("x")), ("b".into(), TypedValue::Null)], "f472e2de-1167-5070-aee9-e2200579ab2c"),
        ("V6", c_columns.clone(), c_columns.into_iter().zip(every_tag).collect(), "0109efb7-da05-5c36-8271-b9bca25f0946"),
        ("V7 clamped", ab(), vec![("a".into(), ts(1_000_000_000_000_000)), ("b".into(), ts(-1_000_000_000_000_000))], "7ce471ce-9dc1-5ecc-9fee-bb48274e4b96"),
        ("V7 bounds", ab(), vec![("a".into(), ts(253_402_300_799_999)), ("b".into(), ts(-62_135_596_800_000))], "7ce471ce-9dc1-5ecc-9fee-bb48274e4b96"),
    ];
    for (label, primary_key, values, expected) in rows {
        let values: BTreeMap<String, TypedValue> = values.into_iter().collect();
        assert_eq!(composite_row_key(&primary_key, &values).to_string(), expected, "{label}");
    }
}

// ── Accepted UUID text (LOCUSKIT_SPEC B-7c) ──
//
// Only the 36-byte hyphenated form, either letter case, passes through as
// its UUID. The simple, braced and urn forms of the same UUID, and the
// hyphenated form followed by NUL and a tail, are not UUID text: they
// derive by SHA-256 like any other id. The expected values are asserted
// identically in Swift's `RowKeyDerivationConformanceTests::
// sharedVectorNonHyphenatedForms`.

const HYPHENATED: &str = "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D";
const NON_HYPHENATED: [(&str, &str); 4] = [
    ("a1b2c3d4e5f64a7b8c9d0e1f2a3b4c5d", "3523a896-09bb-59d5-936a-0a2e30843771"),
    ("{a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d}", "11151389-2f18-5c58-9709-f301ccd7c8d3"),
    ("urn:uuid:a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d", "7a9b6c05-52ba-5e97-8366-6761e652f7e0"),
    ("A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D\0x", "5addf7ff-9ab5-5445-9a0b-a46bd5fce7bc"),
];

#[test]
fn hyphenated_text_in_either_case_passes_through() {
    let id = Uuid::try_parse(HYPHENATED).unwrap();
    assert_eq!(deterministic_row_key(HYPHENATED), id);
    assert_eq!(deterministic_row_key(&HYPHENATED.to_lowercase()), id);
}

#[test]
fn parse_uuid_text_accepts_only_the_hyphenated_form() {
    let id = Uuid::try_parse(HYPHENATED).unwrap();
    assert_eq!(parse_uuid_text(HYPHENATED), Some(id));
    assert_eq!(parse_uuid_text(&HYPHENATED.to_lowercase()), Some(id));
    for (text, _) in NON_HYPHENATED {
        assert_eq!(parse_uuid_text(text), None, "{text:?} is refused");
    }
    assert_eq!(parse_uuid_text(""), None);
    assert_eq!(parse_uuid_text("A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5G"), None, "a non-hex digit");
    assert_eq!(parse_uuid_text("A1B2C3D4E-5F6-4A7B-8C9D-0E1F2A3B4C5D"), None, "a hyphen out of place");
}

#[test]
fn shared_vector_non_hyphenated_forms_derive_as_swift() {
    let id = Uuid::try_parse(HYPHENATED).unwrap();
    for (text, expected) in NON_HYPHENATED {
        let key = deterministic_row_key(text);
        assert_ne!(key, id, "{text:?} is not UUID text");
        assert_eq!(key.to_string(), expected, "{text:?} derives by SHA-256");
    }
}

#[test]
fn sha256_matches_nist_vectors() {
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }
    assert_eq!(
        hex(&sha256::hash(b"")),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hex(&sha256::hash(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

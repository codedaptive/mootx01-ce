// codechi:test zit
use crate::adjectives::AdjectiveExportability;

// --- AdjectiveExportability raw values (bits 12–17, cookbook §2.3) ---

#[test]
fn adjective_exportability_raw_values_match_cookbook() {
    assert_eq!(AdjectiveExportability::Private.raw_value(), 0);
    assert_eq!(AdjectiveExportability::Public.raw_value(), 32);
}

#[test]
fn adjective_exportability_roundtrip() {
    assert_eq!(
        AdjectiveExportability::from_raw(0),
        AdjectiveExportability::Private
    );
    assert_eq!(
        AdjectiveExportability::from_raw(32),
        AdjectiveExportability::Public
    );
}

#[test]
fn adjective_exportability_unknown_falls_back_to_private() {
    for v in [1i64, 8, 16, 31, 33, 48, 63, -1, 255] {
        assert_eq!(
            AdjectiveExportability::from_raw(v),
            AdjectiveExportability::Private,
            "expected Private fallback for raw {v}"
        );
    }
}

// codechi:test zit
use super::{EstateError, LatticeAnchor, OwnerCredentials, RowID};

mod estate_error_text_tests;

#[test]
fn row_id_is_string_alias() {
    // RowID is a type alias for String — assignment and equality must work.
    let id: RowID = "abc-123".to_string();
    assert_eq!(id, "abc-123");
}

#[test]
fn owner_credentials_roundtrip() {
    let creds = OwnerCredentials::new("alice@icloud.com");
    assert_eq!(creds.owner_identifier, "alice@icloud.com");
}

#[test]
fn lattice_anchor_udc_convenience() {
    let anchor = LatticeAnchor::udc("547");
    assert_eq!(anchor.udc_code, "547");
    assert!(anchor.udc_facets.is_none());
    assert!(anchor.wikidata_qid.is_none());
    assert!(anchor.wikidata_qids_secondary.is_none());
}

#[test]
fn lattice_anchor_full() {
    let anchor = LatticeAnchor::new(
        "547",
        Some("541".to_string()),
        Some("Q11351".to_string()),
        Some("Q12345".to_string()),
    );
    assert_eq!(anchor.udc_code, "547");
    assert_eq!(anchor.udc_facets.as_deref(), Some("541"));
    assert_eq!(anchor.wikidata_qid.as_deref(), Some("Q11351"));
    assert_eq!(anchor.wikidata_qids_secondary.as_deref(), Some("Q12345"));
}

#[test]
fn estate_error_substrate_unavailable() {
    let err = EstateError::SubstrateUnavailable("disk full".to_string());
    assert_eq!(
        err,
        EstateError::SubstrateUnavailable("disk full".to_string())
    );
}

#[test]
fn estate_error_manifest_mismatch() {
    let err = EstateError::ManifestMismatch {
        key: "bitmap_layout_version".to_string(),
        found: "2".to_string(),
        expected: "1".to_string(),
    };
    match &err {
        EstateError::ManifestMismatch {
            key,
            found,
            expected,
        } => {
            assert_eq!(key, "bitmap_layout_version");
            assert_eq!(found, "2");
            assert_eq!(expected, "1");
        }
        _ => panic!("wrong variant"),
    }
}

#[test]
fn estate_error_empty_owner_identifier() {
    assert_eq!(
        EstateError::EmptyOwnerIdentifier,
        EstateError::EmptyOwnerIdentifier
    );
}

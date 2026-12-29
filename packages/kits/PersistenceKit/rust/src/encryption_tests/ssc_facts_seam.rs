// codechi:test zit
//! The row-crypto seam on the `ssc_facts` column.

// ─────────────────────────────────────────────────────────────────────────────
// SSC-facts column seam coverage (PERSISTENCEKIT_SPEC §5, row-crypto protected columns).
// The `ssc_facts` column is content-derived SSC fact text and carries the
// same row-level protection class as `content`.
// ─────────────────────────────────────────────────────────────────────────────

use super::*;
use crate::sqlite::{
    assert_content_key_id_invariant, decrypted_for_read, encrypted_for_write,
};
use crate::types::TypedValue;
use std::collections::BTreeMap;

#[test]
fn seals_ssc_facts_alongside_content_and_stamps_key_id() {
    let config = EstateEncryptionConfig::row_encryption();
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Text("d1".to_string()));
    values.insert("content".to_string(), TypedValue::Text("original body".to_string()));
    values.insert("ssc_facts".to_string(), TypedValue::Text("kind: hobby, entity: painting".to_string()));
    let sealed = encrypted_for_write(values, "drawers", &config, &AesGcmAeadProvider).unwrap();
    assert!(matches!(sealed.get("content"), Some(TypedValue::Blob(_))));
    assert!(matches!(sealed.get("ssc_facts"), Some(TypedValue::Blob(_))));
    assert_eq!(
        sealed.get("keyID"),
        Some(&TypedValue::Text(config.key_identifier.clone().unwrap()))
    );
}

#[test]
fn seals_representation_only_value_map() {
    // An SSC-facts write is an UPDATE carrying only the ssc_facts column —
    // the seam must still run for it.
    let config = EstateEncryptionConfig::row_encryption();
    let mut values = BTreeMap::new();
    values.insert("ssc_facts".to_string(), TypedValue::Text("kind: hobby, entity: painting".to_string()));
    let sealed = encrypted_for_write(values, "drawers", &config, &AesGcmAeadProvider).unwrap();
    assert!(matches!(sealed.get("ssc_facts"), Some(TypedValue::Blob(_))));
    assert_eq!(
        sealed.get("keyID"),
        Some(&TypedValue::Text(config.key_identifier.clone().unwrap()))
    );
}

#[test]
fn opens_sealed_ssc_facts_back_to_text() {
    let config = EstateEncryptionConfig::row_encryption();
    let mut values = BTreeMap::new();
    values.insert("content".to_string(), TypedValue::Text("body".to_string()));
    values.insert("ssc_facts".to_string(), TypedValue::Text("kind: hobby, entity: painting".to_string()));
    let sealed = encrypted_for_write(values, "drawers", &config, &AesGcmAeadProvider).unwrap();
    let opened = decrypted_for_read(sealed, "drawers", &config, &AesGcmAeadProvider).unwrap();
    assert_eq!(opened.get("content"), Some(&TypedValue::Text("body".to_string())));
    assert_eq!(
        opened.get("ssc_facts"),
        Some(&TypedValue::Text("kind: hobby, entity: painting".to_string()))
    );
}

#[test]
fn plaintext_mode_passes_ssc_facts_through_unchanged() {
    let config = EstateEncryptionConfig::plaintext();
    let mut values = BTreeMap::new();
    values.insert("ssc_facts".to_string(), TypedValue::Text("kind: hobby, entity: painting".to_string()));
    let out = encrypted_for_write(values, "drawers", &config, &AesGcmAeadProvider).unwrap();
    assert_eq!(
        out.get("ssc_facts"),
        Some(&TypedValue::Text("kind: hobby, entity: painting".to_string()))
    );
    assert!(!out.contains_key("keyID"));
}

#[test]
fn invariant_refuses_plaintext_ssc_facts_without_key_id() {
    let config = EstateEncryptionConfig::row_encryption();
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Text("d1".to_string()));
    values.insert(
        "ssc_facts".to_string(),
        TypedValue::Text("kind: location, entity: Paris".to_string()),
    );
    assert!(assert_content_key_id_invariant(&values, "drawers", &config).is_err());
    // NULL ssc_facts (the cleared-representation write) is exempt —
    // clearing carries nothing to encrypt.
    let mut cleared = BTreeMap::new();
    cleared.insert("id".to_string(), TypedValue::Text("d1".to_string()));
    cleared.insert("ssc_facts".to_string(), TypedValue::Null);
    assert!(assert_content_key_id_invariant(&cleared, "drawers", &config).is_ok());
    // Empty-string protected text is the erasure-scrub exemption.
    let mut scrub = BTreeMap::new();
    scrub.insert("content".to_string(), TypedValue::Text(String::new()));
    assert!(assert_content_key_id_invariant(&scrub, "drawers", &config).is_ok());
}

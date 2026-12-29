// codechi:test zit
//! Mode 2 reads of a protected text column stored in PostgreSQL's hex form.

// ─────────────────────────────────────────────────────────────────────────────
// Mode 2 read of a protected text column: `decrypted_for_read` opens the sealed
// `"\x"` + lowercase hex form PostgreSQL stores.
// ─────────────────────────────────────────────────────────────────────────────

use super::*;
use crate::sqlite::{decrypted_for_read, encrypted_for_write};
use crate::types::TypedValue;
use std::collections::BTreeMap;

fn row(text: String, key_id: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("content".into(), TypedValue::Text(text)),
        ("keyID".into(), TypedValue::Text(key_id.into())),
    ])
}

#[test]
fn hex_text_sealed_value_opens_back_to_plaintext() {
    let config = EstateEncryptionConfig::row_encryption();
    let values = BTreeMap::from([("content".into(), TypedValue::Text("a known secret".into()))]);
    let mut sealed = encrypted_for_write(values, "drawers", &config, &AesGcmAeadProvider).unwrap();
    let TypedValue::Blob(bytes) = sealed.remove("content").unwrap() else { panic!("expected sealed blob") };
    let hex: String = bytes.iter().map(|byte| format!("{byte:02x}")).collect();
    sealed.insert("content".into(), TypedValue::Text(format!("\\x{hex}")));
    let opened = decrypted_for_read(sealed, "drawers", &config, &AesGcmAeadProvider).unwrap();
    assert_eq!(opened.get("content"), Some(&TypedValue::Text("a known secret".into())));
}

#[test]
fn hex_text_that_looks_sealed_but_fails_to_open_is_an_error() {
    let config = EstateEncryptionConfig::row_encryption();
    let values = row(format!("\\x{}", "0".repeat(56)), config.key_identifier.as_deref().unwrap());
    assert!(decrypted_for_read(values, "drawers", &config, &AesGcmAeadProvider).is_err());
}

#[test]
fn hex_text_not_in_the_sealed_form_passes_through() {
    let config = EstateEncryptionConfig::row_encryption();
    for text in [
        "0".repeat(56),
        format!("\\x{}", "AB".repeat(28)),
        format!("\\X{}", "00".repeat(28)),
        format!("\\x{}", "0".repeat(57)),
        format!("\\x{}g0", "00".repeat(27)),
        format!("\\x{}", "00".repeat(27)),
        String::new(),
    ] {
        let values = row(text, config.key_identifier.as_deref().unwrap());
        assert_eq!(decrypted_for_read(values.clone(), "drawers", &config, &AesGcmAeadProvider).unwrap(), values);
    }
}

#[test]
fn hex_text_with_a_mismatched_key_id_passes_through() {
    let config = EstateEncryptionConfig::row_encryption();
    let values = row(format!("\\x{}", "00".repeat(28)), "other-key");
    assert_eq!(decrypted_for_read(values.clone(), "drawers", &config, &AesGcmAeadProvider).unwrap(), values);
}

#[test]
fn hex_text_outside_row_encryption_passes_through() {
    for config in [EstateEncryptionConfig::plaintext(), EstateEncryptionConfig::full_database()] {
        let values = row(format!("\\x{}", "00".repeat(28)), config.key_identifier.as_deref().unwrap_or("key"));
        assert_eq!(decrypted_for_read(values.clone(), "drawers", &config, &AesGcmAeadProvider).unwrap(), values);
    }
}

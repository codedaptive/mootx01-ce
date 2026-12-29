// codechi:test rit
//! `raw_key_hex_literal`, the check every SQL site applies to the
//! whole-file key, and the 32-byte refusal of `full_database_key_hex` and
//! `raw_key_literal`.
use super::*;
use super::raw_key_hex_literal::raw_key_literal;
use crate::{StorageError, StorageResult};

const VALID: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// The refusal is `InvalidConfiguration` with the fixed reason, and its
/// display and debug text do not carry `key`.
fn assert_refused(result: StorageResult<impl std::fmt::Debug>, key: &str, name: &str) {
    let err = result.expect_err(name);
    match &err {
        StorageError::InvalidConfiguration { reason } => assert_eq!(reason, RAW_KEY_REFUSAL, "{name}"),
        other => panic!("{name}: expected InvalidConfiguration, got {other}"),
    }
    if !key.is_empty() {
        assert!(!err.to_string().contains(key), "{name}: the refusal must not echo the key");
        assert!(!format!("{err:?}").contains(key), "{name}: the refusal must not echo the key");
    }
}

#[test]
fn the_check_refuses_every_malformed_key_and_accepts_64_ascii_hex() {
    let malformed = [
        ("fullwidth digits", "\u{FF10}".repeat(64)),
        ("63 hex characters", VALID[..63].to_string()),
        ("65 hex characters", format!("{VALID}a")),
        ("64 non-hex characters", "g".repeat(64)),
        ("quote injection", format!("00'\"; DROP TABLE t; --{}", "0".repeat(37))),
        ("hex plus a combining accent", format!("{}e\u{301}", &VALID[..63])),
    ];
    for (name, key) in &malformed {
        assert_refused(raw_key_hex_literal(Some(key)), key, name);
    }
    let upper = VALID.to_uppercase();
    assert_eq!(raw_key_hex_literal(Some(VALID)).unwrap(), Some(format!("\"x'{VALID}'\"")));
    assert_eq!(raw_key_hex_literal(Some(&upper)).unwrap(), Some(format!("\"x'{upper}'\"")));
    assert_eq!(raw_key_hex_literal(None).unwrap(), None);
    assert_eq!(raw_key_hex_literal(Some("")).unwrap(), None);
}

#[test]
fn a_key_that_is_not_32_bytes_is_refused_never_read_as_no_key() {
    for count in [0usize, 16, 31, 33, 64] {
        let key = vec![0xABu8; count];
        let hex = estate_encryption::key_hex(&key);
        let config = EstateEncryptionConfig::full_database_with_key(key.clone());
        assert_refused(config.full_database_key_hex(), &hex, &format!("{count}-byte config key"));
        assert_refused(raw_key_literal(&key), &hex, &format!("{count}-byte raw key"));
    }
    let key: Vec<u8> = (0u8..32).collect();
    let hex = estate_encryption::key_hex(&key);
    let config = EstateEncryptionConfig::full_database_with_key(key.clone());
    assert_eq!(config.full_database_key_hex().unwrap(), Some(hex.clone()));
    assert_eq!(raw_key_literal(&key).unwrap(), format!("\"x'{hex}'\""));
    assert_eq!(EstateEncryptionConfig::plaintext().full_database_key_hex().unwrap(), None);
    assert_eq!(EstateEncryptionConfig::row_encryption().full_database_key_hex().unwrap(), None);
}

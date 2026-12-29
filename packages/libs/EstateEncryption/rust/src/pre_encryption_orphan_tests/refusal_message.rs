// codechi:test zut
//! T10 and T11: the refusal's pinned, keyless message and its `PartialEq`.

use super::support::{aside_path, canonical_path, recovery_text, write_file, PLAINTEXT_ASIDE};
use crate::test_support::Scratch;
use crate::*;

/// True when `text` holds `count` or more ASCII hex digits in a row.
fn has_hex_run(text: &str, count: usize) -> bool {
    let mut run = 0;
    for c in text.chars() {
        if c.is_ascii_hexdigit() {
            run += 1;
            if run >= count {
                return true;
            }
        } else {
            run = 0;
        }
    }
    false
}

/// True when `needle` occurs in `haystack` as a contiguous run of bytes.
fn contains_bytes(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|window| window == needle)
}

/// T10. The refusal's message is one pinned line with the recovery path interpolated
/// in two places, and it carries no key material. The test key is written to
/// `db.key` in the same directory, so a message that echoed the key's hex or its
/// raw bytes would fail here.
#[test]
fn message_is_pinned_and_keyless() {
    let pinned = |recovery: &str| {
        format!(
            "the estate file is missing and {recovery} holds the estate as it was before \
             encryption. MOOTx01 will not create a new estate in its place. Nothing was \
             written. Rename {recovery} back to the estate's own name, without the \
             .pre-encryption suffix, then start again."
        )
    };

    // The pinned text with a fixed recovery value, built directly.
    let fixed = MigrationError::PreEncryptionOrphan {
        recovery: "/x/estate.sqlite.pre-encryption".into(),
    };
    assert_eq!(fixed.to_string(), pinned("/x/estate.sqlite.pre-encryption"));

    // The refusal the check produces for an orphan aside, with a key in scope.
    let scratch = Scratch::new("message");
    let key: [u8; INSTALL_KEY_BYTE_COUNT] =
        std::array::from_fn(|i| 0x80 | (i as u8).wrapping_mul(7));
    write_file(&scratch.path().join(INSTALL_KEY_FILE_NAME), &key);
    let aside = aside_path(scratch.path());
    write_file(&aside, PLAINTEXT_ASIDE);

    let error = match check_pre_encryption_orphan(&canonical_path(scratch.path())) {
        Err(error) => error,
        Ok(()) => panic!("an orphan aside must refuse"),
    };
    let message = error.to_string();

    assert_eq!(
        message,
        pinned(&recovery_text(&aside)),
        "the message must be the pinned line with the aside interpolated"
    );
    assert!(!message.contains('\n'), "the message must be one line");
    assert!(
        !has_hex_run(&message, 64),
        "the message must not carry a run of 64 hex digits: {message}"
    );
    assert!(
        !message.contains("x'"),
        "the message must not carry an x'...' key literal: {message}"
    );
    let key_hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
    assert!(
        !message.contains(&key_hex),
        "the message must not carry the key's hex"
    );
    assert!(
        !contains_bytes(message.as_bytes(), &key),
        "the message must not carry the key's raw bytes"
    );
}

/// T11. `PartialEq` on the refusal compares the recovery text. Two refusals naming
/// the same aside are equal, two naming different asides are not, and a refusal is
/// never equal to `SourceNotPlaintext` carrying the same path text.
#[test]
fn equatable() {
    let scratch = Scratch::new("equatable");
    let aside = aside_path(scratch.path());
    write_file(&aside, PLAINTEXT_ASIDE);
    let canonical = canonical_path(scratch.path());

    let first = check_pre_encryption_orphan(&canonical).unwrap_err();
    let second = check_pre_encryption_orphan(&canonical).unwrap_err();
    assert_eq!(first, second, "two refusals naming the same aside must be equal");

    let recovery = recovery_text(&aside);
    assert_eq!(
        first,
        MigrationError::PreEncryptionOrphan {
            recovery: recovery.clone(),
        }
    );

    let elsewhere = MigrationError::PreEncryptionOrphan {
        recovery: "/elsewhere/estate.sqlite.pre-encryption".into(),
    };
    assert_ne!(first, elsewhere, "refusals naming different asides must differ");

    let source = MigrationError::SourceNotPlaintext { path: recovery };
    assert_ne!(
        first, source,
        "a refusal must not equal SourceNotPlaintext with the same path text"
    );
}

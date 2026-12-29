// codechi:test rit
use crate::estate_catalog::{EstateBackend, EstateManifestEncryption, EstateRecord, EstateRecordKind};
use persistence_kit::INSTALL_KEY_FILE;
use super::{EstateOpenPosture, EstatePostureMismatch};
use super::test_support::scratch;

#[test]
fn refresh_encryption_matches_posture_contract() {
    use EstateManifestEncryption::{Encrypted, Off, Plaintext};
    use EstatePostureMismatch::{EncryptedDeclaredOnTransientEstate, PlaintextRequestedOnNonPlaintextFile};
    let mut failures = Vec::new();
    for (name, kind, request, declaration, ciphertext, key, expected) in [
        ("transient encrypted declaration", EstateRecordKind::Transient, Off, Some(Encrypted), false, false, Err(EncryptedDeclaredOnTransientEstate)),
        ("transient absent", EstateRecordKind::Transient, Encrypted, None, false, false, Ok(Some(Off))),
        ("transient off", EstateRecordKind::Transient, Plaintext, Some(Off), false, false, Ok(Some(Off))),
        ("transient plaintext", EstateRecordKind::Transient, Encrypted, Some(Plaintext), false, false, Ok(Some(Off))),
        ("transient absent off request", EstateRecordKind::Transient, Off, None, false, false, Ok(Some(Off))),
        ("transient absent plaintext request", EstateRecordKind::Transient, Plaintext, None, false, false, Ok(Some(Off))),
        ("transient off off request", EstateRecordKind::Transient, Off, Some(Off), false, false, Ok(Some(Off))),
        ("transient off encrypted request", EstateRecordKind::Transient, Encrypted, Some(Off), false, false, Ok(Some(Off))),
        ("transient plaintext off request", EstateRecordKind::Transient, Off, Some(Plaintext), false, false, Ok(Some(Off))),
        ("transient plaintext plaintext request", EstateRecordKind::Transient, Plaintext, Some(Plaintext), false, false, Ok(Some(Off))),
        ("transient encrypted encrypted request", EstateRecordKind::Transient, Encrypted, Some(Encrypted), false, false, Err(EncryptedDeclaredOnTransientEstate)),
        ("transient encrypted plaintext request", EstateRecordKind::Transient, Plaintext, Some(Encrypted), false, false, Err(EncryptedDeclaredOnTransientEstate)),
        ("encrypted request, ciphertext, plaintext declaration, key held", EstateRecordKind::Registered, Encrypted, Some(Plaintext), true, true, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("encrypted request, ciphertext, plaintext declaration, key missing", EstateRecordKind::Registered, Encrypted, Some(Plaintext), true, false, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("encrypted request, ciphertext, off declaration, key held", EstateRecordKind::Registered, Encrypted, Some(Off), true, true, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("encrypted request, ciphertext, off declaration, key missing", EstateRecordKind::Registered, Encrypted, Some(Off), true, false, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("ciphertext plaintext requested", EstateRecordKind::Registered, Plaintext, Some(Plaintext), true, false, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("off request, ciphertext, no manifest", EstateRecordKind::Registered, Off, None, true, false, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("off request, ciphertext, manifest encrypted", EstateRecordKind::Registered, Off, Some(Encrypted), true, false, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("off request, ciphertext, manifest plaintext", EstateRecordKind::Registered, Off, Some(Plaintext), true, false, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("off request, ciphertext, manifest off", EstateRecordKind::Registered, Off, Some(Off), true, false, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("plaintext request, ciphertext, no key", EstateRecordKind::Registered, Plaintext, None, true, false, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("plaintext request, ciphertext, manifest encrypted", EstateRecordKind::Registered, Plaintext, Some(Encrypted), true, false, Err(PlaintextRequestedOnNonPlaintextFile)),
        ("plaintext request, ciphertext, manifest off", EstateRecordKind::Registered, Plaintext, Some(Off), true, false, Err(PlaintextRequestedOnNonPlaintextFile)),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = scratch(name);
            let record = EstateRecord::with("estate", &dir, kind, EstateBackend::Sqlite);
            if ciphertext { std::fs::write(record.database_path(), [0xa7; 4096]).unwrap(); }
            if key { std::fs::write(dir.join(INSTALL_KEY_FILE), [42u8; 32]).unwrap(); }
            assert_eq!(EstateOpenPosture::refresh_encryption(&record, request, declaration), expected, "{name}");
        }).is_err() { failures.push(name); }
    }
    for (name, declaration, expected) in [
        ("postgres transient encrypted", Some(Encrypted), Err(EncryptedDeclaredOnTransientEstate)),
        ("postgres transient plaintext", Some(Plaintext), Ok(Some(Off))),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = scratch(name);
            let backend = EstateBackend::Postgresql { connection_string: "postgres://localhost/test".into() };
            let record = EstateRecord::with("estate", &dir, EstateRecordKind::Transient, backend);
            assert_eq!(EstateOpenPosture::refresh_encryption(&record, Encrypted, declaration), expected, "{name}");
        }).is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn posture_mismatch_display_matches_contract() {
    for (error, text) in [
        (EstatePostureMismatch::EncryptedDeclaredOnTransientEstate, "the estate's manifest declares an encrypted estate, but the estate is transient: a transient estate carries no key and is never encrypted. Nothing was created or written: open it as a registered estate."),
        (EstatePostureMismatch::EncryptedEstateKeyMissing, "the estate's manifest declares a plaintext estate over an encrypted database file, and the estate's key is not held, so the encrypted posture cannot be recorded. Nothing was written: restore the estate's key, then run mootx01 upgrade again."),
    ] { assert_eq!(error.to_string(), text); }
}

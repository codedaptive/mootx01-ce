use persistence_kit::INSTALL_KEY_FILE;

use crate::estate_catalog::{
    EstateBackend, EstateCatalog, EstateManifest, EstateManifestEncryption, EstateRecord, EstateRecordKind,
};
use crate::estate_format::EstateFormatVersion;
use crate::EstatePostureMismatch;
use super::EstateOpenPosture;
use super::test_support::scratch;

#[test]
fn require_requested_posture_matches_requested_posture_fixtures() {
    use EstateManifestEncryption::{Encrypted, Off, Plaintext};
    use EstatePostureMismatch::{EncryptedRequestedOnPlaintextFile as P2, PlaintextRequestedOnNonPlaintextFile as P1};

    let plaintext: &[u8] = b"SQLite format 3\0 and a body";
    let ciphertext = [0xA7; 4096];
    let mut failures = Vec::new();
    for (name, request, contents, key, declaration, expected) in [
        ("plaintext on plaintext", Plaintext, Some(plaintext), false, None, Ok(())),
        ("plaintext on ciphertext", Plaintext, Some(&ciphertext[..]), false, None, Err(P1)),
        ("encrypted on ciphertext", Encrypted, Some(&ciphertext[..]), false, None, Ok(())),
        ("encrypted on plaintext, no key", Encrypted, Some(plaintext), false, None, Err(P2)),
        ("encrypted on plaintext, key", Encrypted, Some(plaintext), true, None, Ok(())),
        ("plaintext on absent, no key", Plaintext, None, false, None, Ok(())),
        ("plaintext on absent, key", Plaintext, None, true, None, Ok(())),
        // The check never reads `estate.json`: a declaration changes nothing.
        ("plaintext on absent, key, declared off", Plaintext, None, true, Some(Off), Ok(())),
        ("plaintext on absent, key, declared plaintext", Plaintext, None, true, Some(Plaintext), Ok(())),
        ("plaintext on empty, key", Plaintext, Some(&b""[..]), true, None, Ok(())),
        ("encrypted on absent, key", Encrypted, None, true, None, Ok(())),
        ("encrypted on absent, no key", Encrypted, None, false, None, Ok(())),
        ("encrypted on empty, no key", Encrypted, Some(&b""[..]), false, None, Ok(())),
        ("row encryption on ciphertext", Encrypted, Some(&ciphertext[..]), false, None, Ok(())),
        ("plaintext on plaintext, key", Plaintext, Some(plaintext), true, None, Ok(())),
        ("plaintext on ciphertext, key", Plaintext, Some(&ciphertext[..]), true, None, Err(P1)),
        ("plaintext on empty, no key", Plaintext, Some(&b""[..]), false, None, Ok(())),
        ("encrypted on ciphertext, key", Encrypted, Some(&ciphertext[..]), true, None, Ok(())),
        ("encrypted on empty, key", Encrypted, Some(&b""[..]), true, None, Ok(())),
        ("off on ciphertext", Off, Some(&ciphertext[..]), false, None, Ok(())),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = scratch(name);
            let record = EstateRecord::with("estate", &dir, EstateRecordKind::Registered, EstateBackend::Sqlite);
            if let Some(contents) = contents {
                std::fs::write(record.database_path(), contents).unwrap();
            }
            if key {
                std::fs::write(dir.join(INSTALL_KEY_FILE), [42u8; 32]).unwrap();
            }
            if let Some(declaration) = declaration {
                let manifest = EstateManifest::new("estate", 1, EstateFormatVersion::CURRENT, declaration, "2026-09-08T00:00:00Z");
                EstateCatalog::write_manifest(&manifest, &record).unwrap();
            }
            let actual = EstateOpenPosture::require_requested_posture(&record, request);
            assert_eq!(actual, expected, "{name}");
            if let Err(error) = actual {
                let text = match error {
                    P1 => "the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture.",
                    P2 => "the request declares an encrypted estate, but the file is a plaintext SQLite database. A mount does not change the posture: request the plaintext posture the file has, or have the owner encrypt the estate with mootx01 upgrade.",
                    other => panic!("{name}: unexpected refusal {other:?}"),
                };
                assert_eq!(error.to_string(), text, "{name}");
            }
        }).is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn transient_requires_requested_posture() {
    use EstateManifestEncryption::{Encrypted, Plaintext};
    let mut failures = Vec::new();
    for (name, requested, expected) in [
        ("encrypted", Encrypted, Err(EstatePostureMismatch::EncryptedDeclaredOnTransientEstate)),
        ("plaintext", Plaintext, Ok(())),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = scratch(name);
            let record = EstateRecord::with("estate", &dir, EstateRecordKind::Transient, EstateBackend::Sqlite);
            assert_eq!(EstateOpenPosture::require_requested_posture(&record, requested), expected);
        }).is_err() { failures.push(name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn non_sqlite_backend_is_skipped() {
    let dir = scratch("non-sqlite backend is skipped");
    let backend = EstateBackend::Postgresql { connection_string: "postgres://localhost/test".into() };
    let record = EstateRecord::with("estate", &dir, EstateRecordKind::Registered, backend);
    std::fs::write(record.database_path(), [0xA7; 4096]).unwrap();
    assert_eq!(EstateOpenPosture::require_requested_posture(&record, EstateManifestEncryption::Plaintext), Ok(()));
}

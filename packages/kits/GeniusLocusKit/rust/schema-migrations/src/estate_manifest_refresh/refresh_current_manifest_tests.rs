// codechi:test rit
use super::*;
use genius_locus_kit::estate_catalog::EstateManifestEncryption::{Encrypted, Off, Plaintext};
use genius_locus_kit::estate_catalog::{EstateBackend, EstateCatalog, EstateRecord, EstateRecordKind};
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstatePostureMismatch::{EncryptedDeclaredOnTransientEstate, EncryptedRequestedOnPlaintextFile, PlaintextRequestedOnNonPlaintextFile};
use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

#[test]
fn refresh_current_manifest_answers_each_estate_state() {
    use ManifestRefreshError::PostureMismatch;
    use ManifestRefreshOutcome::{AlreadyMatched, Pending, Written};
    let ciphertext: &[u8] = &[0xA7; 4096];
    let plaintext: &[u8] = b"SQLite format 3\0 and a body";
    let mut failures = Vec::new();
    for (row, kind, admitted, database, key, empty_manifest, encryption, declaration, expected) in [
        ("install plaintext", EstateRecordKind::Registered, false, None, false, false, Plaintext, None, Ok(Some(Plaintext))),
        ("install off", EstateRecordKind::Registered, false, None, false, false, Off, None, Ok(Some(Off))),
        ("install encrypted", EstateRecordKind::Registered, false, None, false, false, Encrypted, None, Ok(Some(Encrypted))),
        ("admitted plaintext", EstateRecordKind::Registered, true, None, false, false, Plaintext, None, Ok(Some(Plaintext))),
        ("admitted off", EstateRecordKind::Registered, true, None, false, false, Off, None, Ok(Some(Off))),
        ("admitted encrypted", EstateRecordKind::Registered, true, None, false, false, Encrypted, None, Ok(Some(Encrypted))),
        ("ciphertext declared plaintext", EstateRecordKind::Registered, true, Some(ciphertext), false, false, Plaintext, Some(Plaintext), Err(PostureMismatch(PlaintextRequestedOnNonPlaintextFile))),
        ("ciphertext declared plaintext, encrypted request, key", EstateRecordKind::Registered, true, Some(ciphertext), true, false, Encrypted, Some(Plaintext), Err(PostureMismatch(PlaintextRequestedOnNonPlaintextFile))),
        ("ciphertext declared plaintext, encrypted request, no key", EstateRecordKind::Registered, true, Some(ciphertext), false, false, Encrypted, Some(Plaintext), Err(PostureMismatch(PlaintextRequestedOnNonPlaintextFile))),
        ("ciphertext declared off", EstateRecordKind::Registered, true, Some(ciphertext), false, false, Plaintext, Some(Off), Err(PostureMismatch(PlaintextRequestedOnNonPlaintextFile))),
        ("plaintext declared plaintext", EstateRecordKind::Registered, true, Some(plaintext), false, false, Plaintext, Some(Plaintext), Ok(Some(Plaintext))),
        ("plaintext declared encrypted", EstateRecordKind::Registered, true, Some(plaintext), false, false, Plaintext, Some(Encrypted), Err(PostureMismatch(EncryptedRequestedOnPlaintextFile))),
        ("plaintext undeclared", EstateRecordKind::Registered, true, Some(plaintext), false, false, Encrypted, None, Ok(Some(Encrypted))),
        ("absent declared encrypted", EstateRecordKind::Registered, true, None, false, false, Encrypted, Some(Encrypted), Ok(Some(Encrypted))),
        ("empty declared encrypted", EstateRecordKind::Registered, true, Some(&b""[..]), false, false, Encrypted, Some(Encrypted), Ok(Some(Encrypted))),
        ("pending declared encrypted", EstateRecordKind::Registered, true, Some(plaintext), true, false, Plaintext, Some(Encrypted), Ok(Some(Encrypted))),
        ("pending declared plaintext", EstateRecordKind::Registered, true, Some(plaintext), true, false, Encrypted, Some(Plaintext), Ok(Some(Plaintext))),
        ("pending undeclared encrypted", EstateRecordKind::Registered, true, Some(plaintext), true, false, Encrypted, None, Ok(None)),
        ("pending undeclared plaintext", EstateRecordKind::Registered, true, Some(plaintext), true, false, Plaintext, None, Ok(None)),
        ("pending declared off", EstateRecordKind::Registered, true, Some(plaintext), true, false, Encrypted, Some(Off), Ok(Some(Off))),
        ("pending requested off", EstateRecordKind::Registered, true, Some(plaintext), true, false, Off, Some(Encrypted), Ok(Some(Off))),
        ("zero-length manifest", EstateRecordKind::Registered, false, None, false, true, Encrypted, None, Ok(Some(Encrypted))),
        ("transient absent", EstateRecordKind::Transient, false, None, false, false, Encrypted, None, Ok(Some(Off))),
        ("transient off", EstateRecordKind::Transient, false, None, false, false, Encrypted, Some(Off), Ok(Some(Off))),
        ("transient plaintext", EstateRecordKind::Transient, false, None, false, false, Encrypted, Some(Plaintext), Ok(Some(Off))),
        ("transient encrypted", EstateRecordKind::Transient, false, None, false, false, Encrypted, Some(Encrypted), Err(PostureMismatch(EncryptedDeclaredOnTransientEstate))),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = crate::test_scratch::ScratchDir::new(&format!("refresh-current-{row}"));
            let record = EstateRecord::with("scratch", &dir, kind, EstateBackend::Sqlite);
            if let Some(contents) = database { std::fs::write(record.database_path(), contents).unwrap(); }
            if key { std::fs::write(dir.join(INSTALL_KEY_FILE), [42u8; 32]).unwrap(); }
            if empty_manifest { std::fs::write(record.manifest_path(), b"").unwrap(); }
            let token = mint_schema_upgrade_admission();
            let write = |now| refresh_current_manifest(&record, admitted.then_some(&token), encryption, declaration, now);
            let outcome = expected.clone().map(|value| if value.is_some() { Written } else { Pending });
            assert_eq!(write(1_788_825_600_000), outcome, "{row}");
            let Ok(Some(word)) = expected else {
                assert!(!record.manifest_path().exists(), "{row}");
                if row == "transient encrypted" {
                    assert!(!record.database_path().exists());
                    assert!(!dir.join(INSTALL_KEY_FILE).exists());
                }
                return;
            };
            let manifest = EstateCatalog::read_manifest(&record).unwrap();
            assert_eq!((manifest.encryption, manifest.format_version, manifest.created.as_str()),
                       (word, EstateFormatVersion::CURRENT, "2026-09-08T00:00:00Z"), "{row}");
            let bytes = std::fs::read(record.manifest_path()).unwrap();
            assert_eq!(write(1_788_825_600_000), Ok(AlreadyMatched), "{row}");
            assert_eq!(std::fs::read(record.manifest_path()).unwrap(), bytes, "{row}");
        }).is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

// codechi:test rit
// Tests of the R-32 encryption-pending report.

use persistence_kit::INSTALL_KEY_FILE;

use crate::estate_catalog::EstateBackend;
use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use crate::estate_catalog::EstateRecordKind;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;
use super::EstateOpenPostureKind;
use super::test_support::*;

#[test]
fn encryption_pending_refuses_a_manifest_naming_another_estate() {
    let mut failures = Vec::new();
    for (row, bytes, expected) in [
        ("absent", None, false),
        ("empty", Some(Vec::new()), false),
        ("plaintext", Some(b"SQLite format 3\0 and a body".to_vec()), true),
        ("ciphertext", Some(vec![0x9a; 64]), false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let root = scratch(&format!("pending-foreign-{row}"));
            let dir = root.join("own-estate");
            std::fs::create_dir_all(&dir).unwrap();
            let own = EstateRecord::new("own-estate", &dir);
            let named = EstateRecord::new("someone-else", &dir);
            if let Some(content) = &bytes { std::fs::write(own.database_path(), content).unwrap(); }
            // Written directly: create_install_key refuses beside a ciphertext estate.
            std::fs::write(dir.join(INSTALL_KEY_FILE), [0x11u8; 32]).unwrap();
            write_estate_manifest(&named, EstateManifestEncryption::Encrypted);
            let refused = EstateOpenPosture::encryption_pending(&own);
            assert!(matches!(refused, Err(EstateOpenPostureError::ManifestRefused(_))), "{refused:?}");
            assert_eq!(EstateOpenPosture::encryption_pending(&named), Ok(expected));
        });
        if result.is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

/// R-32: the file's header decides. A key beside a plaintext file opens
/// plaintext, loads no key, and reports encryption pending.
#[test]
fn a_key_beside_a_plaintext_file_reports_encryption_pending() {
    let dir = scratch("plaintext-pending");
    let db = dir.join("estate.sqlite");
    std::fs::write(&db, b"SQLite format 3\0 and a body").unwrap();
    let backup = scratch_backup(&dir);
    let (without_key, _, _) = EstateOpenPosture::resolve_file(&db, true, None, Some(&backup)).unwrap();
    assert_eq!(without_key.kind, EstateOpenPostureKind::ExistingPlaintext);
    assert!(!without_key.encryption_pending);
    assert_eq!(without_key.encryption_pending_notice(), None);
    std::fs::write(dir.join(INSTALL_KEY_FILE), [0x11u8; 32]).unwrap();
    let (with_key, _, _) = EstateOpenPosture::resolve_file(&db, true, None, Some(&backup)).unwrap();
    assert_eq!(with_key.kind, EstateOpenPostureKind::ExistingPlaintext);
    assert!(with_key.is_plaintext());
    assert!(with_key.encryption_pending);
    assert_eq!(with_key.encryption_pending_notice(), Some("encryption pending: run mootx01 upgrade"));
    assert_eq!(backup_records(&dir), 0, "a plaintext file's key is never loaded");
}

#[test]
fn encryption_pending_answers_from_header_and_key_path_and_creates_nothing() {
    let dir = scratch("pending-probe");
    let registered = EstateRecord::with("reg", dir.join("reg"), EstateRecordKind::Registered, EstateBackend::Sqlite);
    let transient = EstateRecord::with("tmp", dir.join("tmp"), EstateRecordKind::Transient, EstateBackend::Sqlite);
    let key_of = |r: &EstateRecord| r.directory.join(INSTALL_KEY_FILE);
    let backup = scratch_backup(&dir);

    assert!(!EstateOpenPosture::encryption_pending(&registered).unwrap());
    assert!(!registered.directory.exists(), "the probe creates no directory");
    assert!(!key_of(&registered).exists(), "the probe creates no key");
    assert_eq!(backup_records(&dir), 0, "the probe writes no backup record");

    for r in [&registered, &transient] {
        std::fs::create_dir_all(&r.directory).unwrap();
        std::fs::write(r.database_path(), b"SQLite format 3\0 and a body").unwrap();
    }
    assert!(!EstateOpenPosture::encryption_pending(&registered).unwrap());
    assert!(!key_of(&registered).exists(), "the probe creates no key beside a plaintext file");

    for r in [&registered, &transient] {
        std::fs::write(key_of(r), [0x11u8; 32]).unwrap();
    }
    assert!(EstateOpenPosture::encryption_pending(&registered).unwrap());
    assert!(!EstateOpenPosture::encryption_pending(&transient).unwrap(), "a transient estate has no custody");
    for r in [&registered, &transient] {
        let (resolved, _, _) = EstateOpenPosture::resolve_file(&r.database_path(), r.kind == EstateRecordKind::Registered, None, Some(&backup)).unwrap();
        assert_eq!(EstateOpenPosture::encryption_pending(r).unwrap(), resolved.encryption_pending,
                   "{}: the probe and resolve agree", r.name);
    }

    for (encryption, expected) in [
        (EstateManifestEncryption::Off, false),
        (EstateManifestEncryption::Plaintext, false),
        (EstateManifestEncryption::Encrypted, true),
    ] {
        write_estate_manifest(&registered, encryption);
        assert_eq!(EstateOpenPosture::encryption_pending(&registered).unwrap(), expected, "{encryption:?}");
    }
    std::fs::remove_file(registered.manifest_path()).unwrap();

    #[cfg(unix)]
    {
        std::fs::remove_file(key_of(&registered)).unwrap();
        std::os::unix::fs::symlink(dir.join("nowhere"), key_of(&registered)).unwrap();
        assert!(EstateOpenPosture::encryption_pending(&registered).unwrap(), "a dangling link at the key path counts as occupied");
        std::fs::remove_file(key_of(&registered)).unwrap();
        std::fs::write(key_of(&registered), [0x11u8; 32]).unwrap();
    }

    std::fs::write(registered.database_path(), [0x9au8; 64]).unwrap();
    assert!(!EstateOpenPosture::encryption_pending(&registered).unwrap());
    std::fs::write(registered.database_path(), b"").unwrap();
    assert!(!EstateOpenPosture::encryption_pending(&registered).unwrap());

    let pg = EstateRecord::with("pg", dir.join("pg"), EstateRecordKind::Registered,
                                EstateBackend::Postgresql { connection_string: "postgresql://h/d".into() });
    assert!(!EstateOpenPosture::encryption_pending(&pg).unwrap());

    assert_eq!(std::fs::read(key_of(&registered)).unwrap(), [0x11u8; 32], "the key file is untouched");
    assert!(!dir.join("pg").exists());
    assert_eq!(backup_records(&dir), 0, "no backup record from any probe");
}

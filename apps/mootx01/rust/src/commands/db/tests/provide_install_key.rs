// codechi:test rit
use super::*;

#[test]
fn empty_database_encrypted_manifest_without_key_is_refused() {
    let s = scratch_directory("provide-empty-encrypted");
    let record = EstateRecord::new("work", key_directory(&s));
    let database = record.database_path();
    std::fs::write(&database, b"").unwrap();
    let manifest = record.manifest_path();
    let encrypted = EstateManifest::new("work", composite_schema_version(), EstateFormatVersion::CURRENT,
        EstateManifestEncryption::Encrypted, "2023-11-14T22:13:20Z");
    EstateCatalog::write_manifest(&encrypted, &record).unwrap();
    let before = std::fs::read(&manifest).unwrap();
    let error = provide_install_key(&database, Some(EstateManifestEncryption::Encrypted), &s.backup())
        .err().expect("an empty encrypted estate without a key must refuse");
    assert_eq!(error.downcast_ref::<EstateOpenPostureError>(), Some(&EstateOpenPostureError::EncryptedManifestWithoutKey {
        database: database.clone(), manifest: manifest.clone(),
    }));
    assert_eq!(error.to_string(), format!(
        "the estate at {} cannot be opened: its manifest {} declares it encrypted, but its database file holds no data and no key was ever made for it. An estate left this way was created manifest-first, before its key. MOOTx01 will not make a key for an estate whose manifest already declares encryption. The estate holds no data: remove it and create it again.",
        database.display(), manifest.display(),
    ));
    assert_eq!(std::fs::read(&manifest).unwrap(), before);
    assert!(std::fs::read(database).unwrap().is_empty());
    assert!(!record.directory.join(INSTALL_KEY_FILE).exists());
    assert_eq!(backup_entries(&s), 0);
}

#[cfg(unix)]
#[test]
fn provide_creates_a_0600_key_and_one_backup_record() {
    let s = scratch_directory("provide-create");
    let directory = key_directory(&s);
    let backup = s.backup();
    assert!(!s.dir.join("key-backup").exists(), "the backup folder is absent before the first call");
    let provided = provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &backup).unwrap();
    assert_eq!(provided.origin, KeyOrigin::Minted, "the first call on an empty directory mints the key");
    let key = provided.key;
    assert_eq!(key.len(), 32);
    let key_path = directory.join(INSTALL_KEY_FILE);
    assert_eq!(std::fs::read(&key_path).unwrap(), key, "db.key holds the returned key");
    assert_eq!(mode_of(&key_path), 0o600, "db.key is owner-only");
    assert_eq!(backup_entries(&s), 1, "the backup folder holds exactly one record");
}

/// An unusable key file with no usable backup is refused, leaving that file
/// and the backup folder as they were: no replacement or backup is written.
#[test]
fn provide_refuses_an_unusable_key_and_leaves_it_and_the_backup_alone() {
    let s = scratch_directory("provide-unusable");
    let directory = key_directory(&s);
    let key_path = directory.join(INSTALL_KEY_FILE);
    std::fs::write(&key_path, b"short").unwrap();
    assert!(provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &s.backup()).is_err(), "a load that cannot read the key refuses");
    assert_eq!(std::fs::read(&key_path).unwrap(), b"short", "the unusable key is not replaced");
    assert_eq!(backup_entries(&s), 0, "no backup record is written for a refused load");
}

/// A surviving backup repairs an unusable regular key file without minting.
#[test]
fn provide_repairs_an_unusable_key_from_its_unchanged_backup() {
    let s = scratch_directory("provide-repair");
    let directory = key_directory(&s);
    let backup = s.backup();
    let saved = provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &backup).unwrap().key;
    let folder = s.dir.join("key-backup");
    let records = backup_bytes(&folder);
    let key_path = directory.join(INSTALL_KEY_FILE);
    std::fs::write(&key_path, b"short").unwrap();

    let provided = provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &backup).unwrap();

    assert_eq!(provided.origin, KeyOrigin::Loaded(InstallKeySource::RestoredFromBackup));
    assert_eq!(provided.key, saved, "the returned key is the backup's original key");
    assert!(std::fs::read(&key_path).unwrap() == saved, "db.key must hold the backed-up 32-byte key");
    #[cfg(unix)]
    assert_eq!(mode_of(&key_path), 0o600, "the repaired key is owner-only");
    assert_eq!(backup_bytes(&folder), records, "record names and bytes are unchanged");
}

/// A repair that cannot stage a replacement refuses before touching estate files.
#[cfg(unix)]
#[test]
fn provide_refuses_a_failed_repair_without_exposing_the_key_or_changing_files() {
    // SAFETY: geteuid has no preconditions; root bypasses directory permissions.
    if unsafe { libc::geteuid() } == 0 {
        return;
    }
    let s = scratch_directory("provide-repair-refused");
    let directory = key_directory(&s);
    let backup = s.backup();
    let saved = provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &backup).unwrap().key;
    let folder = s.dir.join("key-backup");
    let records = backup_bytes(&folder);
    std::fs::write(directory.join(INSTALL_KEY_FILE), b"short").unwrap();
    std::fs::write(directory.join("estate.json"), br#"{"encryption":"plaintext"}"#).unwrap();
    std::fs::write(directory.join("estate.sqlite"), b"untouched estate").unwrap();
    let files = backup_bytes(&directory);
    chmod(&directory, 0o500);
    let _writable = OwnerOnlyOnDrop(directory.clone());

    let error = provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &backup).err()
        .expect("an unusable db.key that cannot be replaced must refuse").to_string();

    assert!(
        error.starts_with("db.key could not be replaced with the key from the key backup. If db.key cannot be read, make it readable by its owner; otherwise move db.key aside. Then run the command again. Cause: "),
        "{error}"
    );
    assert!(error.contains("repair:"), "the underlying repair error is retained: {error}");
    let hex: String = saved.iter().map(|byte| format!("{byte:02x}")).collect();
    for representation in [hex.clone(), hex.to_uppercase(), format!("{saved:?}"), format!("{saved:x?}"), String::from_utf8_lossy(&saved).into_owned()] {
        assert!(!error.contains(&representation), "repair errors must not expose key bytes");
    }
    assert_eq!(backup_bytes(&directory), files, "manifest, key, estate and directory entries stay unchanged");
    assert_eq!(backup_bytes(&folder), records, "backup entries stay unchanged");
}

/// An unreadable `db.key` (mode 0000) beside a good backup record is refused,
/// not replaced from that record (R-237). The file keeps the bytes it held, the
/// backup record is unchanged, and the error names db.key without exposing
/// either key. Root reads a mode-0000 file, so the test is skipped under root.
#[cfg(unix)]
#[test]
fn provide_refuses_unreadable_key_file() {
    // SAFETY: geteuid has no preconditions; root reads a mode-0000 file regardless.
    if unsafe { libc::geteuid() } == 0 {
        eprintln!("skipped: root reads a mode-0000 db.key, so the unreadable case cannot be set up");
        return;
    }
    let s = scratch_directory("provide-unreadable");
    let directory = key_directory(&s);
    let backup = s.backup();
    let saved = provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &backup).unwrap().key;
    let folder = s.dir.join("key-backup");
    let records = backup_bytes(&folder);
    let differing: Vec<u8> = saved.iter().map(|byte| byte ^ 0xff).collect();
    let key_path = directory.join(INSTALL_KEY_FILE);
    std::fs::write(&key_path, &differing).unwrap();
    chmod(&key_path, 0o000);

    let result = provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &backup);
    // The owner's read access comes back before any assertion, so a failing
    // assertion still leaves a readable scratch tree behind.
    let _ = std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600));
    let error = result.err().expect("an unreadable db.key must refuse, not be replaced from its backup").to_string();

    assert!(error.contains("db.key"), "the refusal names db.key: {error}");
    assert!(error.contains("the key file cannot be read"), "the refusal comes from EstateEncryption: {error}");
    for key in [&saved, &differing] {
        let hex: String = key.iter().map(|byte| format!("{byte:02x}")).collect();
        for representation in [
            hex.clone(),
            hex.to_uppercase(),
            format!("{key:?}"),
            format!("{key:x?}"),
            String::from_utf8_lossy(key).into_owned(),
        ] {
            assert!(!error.contains(&representation), "the refusal must not expose key bytes: {error}");
        }
    }
    assert_eq!(std::fs::read(&key_path).unwrap(), differing, "db.key keeps the bytes it held; nothing is written");
    assert_eq!(backup_bytes(&folder), records, "the backup record's name and bytes are unchanged");
}

#[test]
fn provide_returns_the_backed_up_key_when_the_key_file_is_missing() {
    let s = scratch_directory("provide-restore");
    let directory = key_directory(&s);
    let backup = s.backup();
    let first = provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &backup).unwrap().key;
    std::fs::remove_file(directory.join(INSTALL_KEY_FILE)).unwrap();
    let again = provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &backup).unwrap();
    assert_eq!(again.key, first, "the backup restores the same key; no new key is minted");
    assert_eq!(
        again.origin,
        KeyOrigin::Loaded(InstallKeySource::RecreatedFromBackup),
        "a restored key is not minted, so its record is not this caller's to remove"
    );
    assert_eq!(backup_entries(&s), 1, "no second backup record");
}

#[test]
fn provide_returns_the_same_key_when_a_good_key_is_present() {
    let s = scratch_directory("provide-present");
    let directory = key_directory(&s);
    let backup = s.backup();
    let first = provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &backup).unwrap().key;
    let second = provide_install_key(&directory.join(EstateCatalogNames::DATABASE), None, &backup).unwrap();
    assert_eq!(second.key, first, "a second call returns the key already there");
    assert_eq!(
        second.origin,
        KeyOrigin::Loaded(InstallKeySource::KeyFile),
        "a key already on disk is not minted again"
    );
    assert_eq!(backup_entries(&s), 1, "no second backup record");
}

#[test]
fn keyed_create_writes_a_32_byte_key_and_one_backup_record() {
    let s = configuration("create-keyed-backup");
    make(&s, "work", false, 0).unwrap();
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    let key_path = record.directory.join(INSTALL_KEY_FILE);
    assert_eq!(std::fs::read(&key_path).unwrap().len(), 32, "db.key in the estate directory is 32 bytes");
    assert_eq!(backup_entries(&s), 1, "the backup folder holds one record");
}

/// The default (encrypted) create on a fresh directory provides the install
/// key before it writes the manifest that records the encrypted posture.
/// Minting a key is refused over a directory whose manifest already says
/// encrypted, so the reverse order makes every default create fail. The
/// create runs through `make`, which calls `create` as `run` does, with a
/// scratch backup folder and sealed tiers in place of the platform backup
/// and the CLI tier choice. It must return Ok.
#[test]
fn default_create_provides_the_key_before_the_encrypted_manifest_is_written() {
    let s = configuration("create-key-before-manifest");
    make(&s, "work", false, 0).expect("the default create succeeds on a fresh directory");
    let catalog = EstateCatalog::open().unwrap();
    let record = catalog.record_named("work").expect("registered");
    let key = std::fs::read(record.directory.join(INSTALL_KEY_FILE)).expect("db.key exists");
    assert_eq!(key.len(), 32, "db.key is 32 bytes");
    let manifest = EstateCatalog::read_manifest(record).unwrap();
    assert_eq!(manifest.encryption, EstateManifestEncryption::Encrypted, "the manifest records the encrypted posture");
}

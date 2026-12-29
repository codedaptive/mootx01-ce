// codechi:test rit
//! The file's header decides the open: plaintext files open pending, empty files are new estates, a linked empty file is refused.

use super::*;

/// R-32: an install key beside a plaintext estate does not refuse the open.
/// The estate opens plaintext, reads and writes, reports the pending
/// encryption, and stays plaintext on disk until `mootx01 upgrade`.
#[test]
fn install_key_beside_a_plaintext_file_opens_plaintext_and_reports_pending() {
    let scratch = ScratchDir::new("pk_pending_installkey");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    plaintext_estate(&path, &backup);
    create_install_key(&dir, &backup).expect("create install key");

    let s = open(&path, &backup, EstateEncryptionConfig::plaintext());
    assert!(s.encryption_pending(), "a key beside a plaintext file is pending");
    assert_eq!(val(&s, "a").as_deref(), Some("before"), "the plaintext estate reads");
    insert(&s, "b", "after");
    s.close().expect("close");
    assert_eq!(header(&path), PLAINTEXT_MAGIC.to_vec(), "the file stays plaintext until upgrade");
}

/// R-32, Swift parity: a configured FullDatabase key on a plaintext file opens
/// it plaintext, reports pending, and the storage reports the plaintext
/// configuration it opened with (so a shard keyed from it matches the file).
#[test]
fn configured_key_on_a_plaintext_file_opens_plaintext_and_reports_pending() {
    let scratch = ScratchDir::new("pk_pending_configured");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    plaintext_estate(&path, &backup);

    let key: Vec<u8> = (0u8..32).map(|b| b.wrapping_mul(13).wrapping_add(1)).collect();
    let s = open(&path, &backup, EstateEncryptionConfig::full_database_with_key(key));
    assert!(s.encryption_pending());
    assert!(
        s.configuration().encryption_config.key_identifier.is_none(),
        "the storage reports the plaintext configuration it opened with"
    );
    assert_eq!(val(&s, "a").as_deref(), Some("before"));
    s.close().expect("close");
    assert_eq!(header(&path), PLAINTEXT_MAGIC.to_vec());
}

/// R-38: a zero-length file is a new estate, created keyed when the install
/// has a key.
#[test]
fn empty_file_beside_an_install_key_is_created_keyed() {
    let scratch = ScratchDir::new("pk_pending_empty_keyed");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    create_install_key(&dir, &backup).expect("create install key");
    let path = dir.join("estate.sqlite");
    std::fs::write(&path, b"").expect("create empty file");

    let s = open(&path, &backup, EstateEncryptionConfig::plaintext());
    assert!(!s.encryption_pending(), "an empty file is new, not pending");
    insert(&s, "a", "keyed");
    s.close().expect("close");
    assert_ne!(header(&path), PLAINTEXT_MAGIC.to_vec(), "the new estate is encrypted");

    let again = open(&path, &backup, EstateEncryptionConfig::plaintext());
    assert_eq!(val(&again, "a").as_deref(), Some("keyed"), "it reopens under the install key");
}

/// R-38: with no install key, a zero-length file is a new plaintext estate.
#[test]
fn empty_file_without_an_install_key_is_created_plaintext() {
    let scratch = ScratchDir::new("pk_pending_empty_plain");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    let path = dir.join("estate.sqlite");
    std::fs::write(&path, b"").expect("create empty file");

    let s = open(&path, &backup, EstateEncryptionConfig::plaintext());
    assert!(!s.encryption_pending());
    insert(&s, "a", "plain");
    s.close().expect("close");
    assert_eq!(header(&path), PLAINTEXT_MAGIC.to_vec());
}

/// R-55 (Caller duty 9): a zero-length file with a second hard link is not a
/// new estate. The open refuses, at either name, saying it has other links,
/// and writes nothing into the shared inode.
#[cfg(unix)]
#[test]
fn empty_file_with_another_link_is_refused_at_either_name() {
    let scratch = ScratchDir::new("pk_pending_hardlink");
    let backup = backup_in(&scratch);
    let dir = estates_in(&scratch);
    create_install_key(&dir, &backup).expect("create install key");
    let path = dir.join("estate.sqlite");
    std::fs::write(&path, b"").expect("create empty file");
    let other = scratch.path().join("elsewhere.sqlite");
    std::fs::hard_link(&path, &other).expect("hard link");

    for name in [&path, &other] {
        let err = match SqliteStorage::new(config(name, &backup, EstateEncryptionConfig::plaintext())) {
            Ok(_) => panic!("an empty file with other links must not open at {name:?}"),
            Err(e) => e.to_string(),
        };
        assert!(err.contains("other links"), "the refusal says it has other links: {err}");
        assert!(err.contains(&*name.to_string_lossy()), "the refusal names the path: {err}");
    }
    assert_eq!(std::fs::metadata(&path).expect("stat").len(), 0, "nothing was written");
}

/// `encryption_pending` defaults to false for a backend that reads no file.
#[test]
fn encryption_pending_defaults_to_false() {
    let s = InMemoryStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory));
    assert!(!s.encryption_pending());
}

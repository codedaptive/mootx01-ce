// codechi:test zit
//! `queue_sibling` on a SQLite estate: path, options, encryption, determinism.

use persistence_kit::{
    BackendConfiguration, EstateConfiguration, EstateEncryptionConfig, ResidencyHint,
    SqliteSynchronous, SqliteTempStore,
};

#[test]
fn sqlite_sibling_carries_cache_and_temp_store_options() {
    let config = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: "/tmp/estates/estate.sqlite".to_owned(),
            busy_timeout_secs: 5.0,
        },
    )
    .with_sqlite_cache_size(-8192)
    .with_sqlite_temp_store(SqliteTempStore::Memory)
    .with_sqlite_synchronous(SqliteSynchronous::Full);
    let sibling = config.queue_sibling("queue.sqlite").unwrap();
    assert_eq!(sibling.sqlite_cache_size, Some(-8192));
    assert_eq!(sibling.sqlite_temp_store, SqliteTempStore::Memory);
    assert_eq!(sibling.sqlite_synchronous(), SqliteSynchronous::Full);
}

// ─────────────────────────────────────────────────────────────────────────────
// SQLite backend
// ─────────────────────────────────────────────────────────────────────────────

/// SQLite sibling lands in the same directory as the estate DB, with the
/// sibling filename derived from the estate's own file stem + the requested
/// filename (`<stem>.<filename>`). This isolates estates sharing a directory.
#[test]
fn sqlite_sibling_path_is_in_same_directory() {
    let parent_id = uuid::Uuid::new_v4();
    let config = EstateConfiguration::new(
        parent_id,
        BackendConfiguration::Sqlite {
            path: "/tmp/estates/estate.sqlite".to_owned(),
            busy_timeout_secs: 5.0,
        },
    );

    let sibling = config.queue_sibling("queue.sqlite").expect("queue_sibling must not fail for SQLite");

    match &sibling.backend {
        BackendConfiguration::Sqlite { path, .. } => {
            // Sibling filename is <estate-stem>.<filename> — NOT the bare filename.
            // Estate stem "estate" + filename "queue.sqlite" → "estate.queue.sqlite".
            assert!(
                path.ends_with("/estate.queue.sqlite"),
                "expected sibling path to end with /estate.queue.sqlite, got: {path}"
            );
            // Directory must still be /tmp/estates.
            let parent = std::path::Path::new(path)
                .parent()
                .expect("sibling path has a parent dir")
                .to_string_lossy()
                .into_owned();
            assert_eq!(parent, "/tmp/estates");
        }
        other => panic!("expected Sqlite backend on sibling, got {other:?}"),
    }
}

/// Two distinct estate DB files in the SAME directory produce DIFFERENT
/// sibling paths — the core recall-driven dreaming isolation invariant.
/// Each estate's queue is at `<dir>/<estate-stem>.queue.sqlite`, so no two
/// estates share a queue file.
#[test]
fn two_estates_in_same_directory_get_different_sibling_paths() {
    let uuid_a = uuid::Uuid::new_v4();
    let uuid_b = uuid::Uuid::new_v4();
    let config_a = EstateConfiguration::new(
        uuid_a,
        BackendConfiguration::Sqlite {
            path: format!("/tmp/shared-estates/{}.sqlite", uuid_a),
            busy_timeout_secs: 5.0,
        },
    );
    let config_b = EstateConfiguration::new(
        uuid_b,
        BackendConfiguration::Sqlite {
            path: format!("/tmp/shared-estates/{}.sqlite", uuid_b),
            busy_timeout_secs: 5.0,
        },
    );

    let sibling_a = config_a.queue_sibling("queue.sqlite")
        .expect("queue_sibling must not fail for SQLite");
    let sibling_b = config_b.queue_sibling("queue.sqlite")
        .expect("queue_sibling must not fail for SQLite");

    match (&sibling_a.backend, &sibling_b.backend) {
        (
            BackendConfiguration::Sqlite { path: path_a, .. },
            BackendConfiguration::Sqlite { path: path_b, .. },
        ) => {
            // Sibling paths must differ — different estates, same directory.
            assert_ne!(
                path_a, path_b,
                "Two estates in the same dir must produce different queue sibling paths.\n\
                 path_a={path_a}\npath_b={path_b}"
            );
            // Both siblings must still be in the same parent directory.
            let dir_a = std::path::Path::new(path_a)
                .parent().expect("sibling_a has parent").to_string_lossy().into_owned();
            let dir_b = std::path::Path::new(path_b)
                .parent().expect("sibling_b has parent").to_string_lossy().into_owned();
            assert_eq!(dir_a, "/tmp/shared-estates");
            assert_eq!(dir_b, "/tmp/shared-estates");
        }
        other => panic!("expected Sqlite backends on both siblings, got {other:?}"),
    }
}

/// `busy_timeout_secs` from the estate config is preserved on the sibling.
#[test]
fn sqlite_sibling_preserves_busy_timeout() {
    let config = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: "/tmp/estates/estate.sqlite".to_owned(),
            busy_timeout_secs: 12.5,
        },
    );

    let sibling = config.queue_sibling("queue.sqlite").unwrap();

    match &sibling.backend {
        BackendConfiguration::Sqlite { busy_timeout_secs, .. } => {
            assert_eq!(*busy_timeout_secs, 12.5);
        }
        other => panic!("expected Sqlite backend on sibling, got {other:?}"),
    }
}

/// Encryption config is carried over verbatim to the sibling — mode and key
/// identifier are the same (key bytes are cloned, not regenerated).
///
/// This is the core recall-driven dreaming invariant: the queue DB uses the same
/// cipher key as the estate so QueueKit can open it without additional key
/// distribution.
///
/// Note: `EstateEncryptionConfig.key` is `pub(crate)` and not visible to
/// integration tests. We assert equality of the public fields (`mode`,
/// `key_identifier`) instead. The same key identifier on both configs
/// means they reference the same logical key slot — a re-mint would produce
/// a fresh UUID identifier, which would fail the equality check below.
#[test]
fn sqlite_sibling_carries_encryption_config() {
    let encryption = EstateEncryptionConfig::row_encryption();
    let expected_mode = encryption.mode;
    let expected_key_identifier = encryption.key_identifier.clone();

    let mut config = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: "/tmp/estates/estate.sqlite".to_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    // Inject the non-plaintext encryption config.
    config.encryption_config = encryption;

    let sibling = config.queue_sibling("queue.sqlite").unwrap();

    // Mode must be carried over unchanged.
    assert_eq!(sibling.encryption_config.mode, expected_mode);
    // Key identifier must be the same string — not a re-mint.
    // A re-mint would produce a fresh UUID identifier, proving the key was
    // not carried over. Identical identifier proves the config was cloned.
    assert_eq!(sibling.encryption_config.key_identifier, expected_key_identifier);
}

/// The sibling's estate_id is distinct from the parent's estate_id.
#[test]
fn sqlite_sibling_estate_id_differs_from_parent() {
    let parent_id = uuid::Uuid::new_v4();
    let config = EstateConfiguration::new(
        parent_id,
        BackendConfiguration::Sqlite {
            path: "/tmp/e/estate.sqlite".to_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let sibling = config.queue_sibling("queue.sqlite").unwrap();
    assert_ne!(sibling.estate_id, parent_id);
}

/// Two calls with the same input produce equal sibling configurations
/// (deterministic estate_id and path, no Uuid::new_v4() random minting).
#[test]
fn sqlite_sibling_is_deterministic() {
    let parent_id = uuid::Uuid::new_v4();
    let config = EstateConfiguration::new(
        parent_id,
        BackendConfiguration::Sqlite {
            path: "/tmp/e/estate.sqlite".to_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let first  = config.queue_sibling("queue.sqlite").unwrap();
    let second = config.queue_sibling("queue.sqlite").unwrap();

    assert_eq!(first.estate_id, second.estate_id);
    match (&first.backend, &second.backend) {
        (
            BackendConfiguration::Sqlite { path: p1, busy_timeout_secs: bt1 },
            BackendConfiguration::Sqlite { path: p2, busy_timeout_secs: bt2 },
        ) => {
            assert_eq!(p1, p2);
            assert_eq!(bt1, bt2);
        }
        _ => panic!("both calls should return Sqlite backends"),
    }
}

/// The parent's `residency_hint` is forwarded to the SQLite sibling. The
/// parent uses `DiskBacked`, the non-default case, so a sibling built with
/// `ResidencyHint::default()` (`RamResident`) fails the assertion.
#[test]
fn sqlite_sibling_forwards_residency_hint() {
    let mut config = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: "/tmp/e/estate.sqlite".to_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    config.residency_hint = ResidencyHint::DiskBacked;
    let sibling = config.queue_sibling("queue.sqlite").unwrap();
    assert_eq!(sibling.residency_hint, ResidencyHint::DiskBacked);
}

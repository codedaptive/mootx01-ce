// codechi:test zit
//! `queue_sibling` on InMemory and PostgreSQL estates, and per-filename sibling IDs.

use persistence_kit::{
    BackendConfiguration, EstateConfiguration, ResidencyHint, SqliteSynchronous, SqliteTempStore, StorageError,
};

#[test]
fn inmemory_sibling_carries_cache_and_temp_store_options() {
    let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory)
        .with_sqlite_cache_size(1234)
        .with_sqlite_temp_store(SqliteTempStore::Memory)
        .with_sqlite_synchronous(SqliteSynchronous::Full);
    let sibling = config.queue_sibling("queue.sqlite").unwrap();
    assert_eq!(sibling.sqlite_cache_size, Some(1234));
    assert_eq!(sibling.sqlite_temp_store, SqliteTempStore::Memory);
    assert_eq!(sibling.sqlite_synchronous(), SqliteSynchronous::Full);
}

// ─────────────────────────────────────────────────────────────────────────────
// InMemory backend
// ─────────────────────────────────────────────────────────────────────────────

/// An InMemory estate produces an InMemory sibling (ephemeral alongside the
/// ephemeral estate, correct for tests and transient session estates).
#[test]
fn inmemory_sibling_is_inmemory() {
    let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
    let sibling = config.queue_sibling("queue.sqlite").unwrap();
    assert!(
        matches!(sibling.backend, BackendConfiguration::InMemory),
        "expected InMemory backend on sibling, got {:?}",
        sibling.backend
    );
}

/// InMemory sibling estate_id is distinct from the parent's estate_id.
#[test]
fn inmemory_sibling_estate_id_differs_from_parent() {
    let parent_id = uuid::Uuid::new_v4();
    let config = EstateConfiguration::new(parent_id, BackendConfiguration::InMemory);
    let sibling = config.queue_sibling("queue.sqlite").unwrap();
    assert_ne!(sibling.estate_id, parent_id);
}

/// InMemory sibling is deterministic across two calls.
#[test]
fn inmemory_sibling_is_deterministic() {
    let parent_id = uuid::Uuid::new_v4();
    let config = EstateConfiguration::new(parent_id, BackendConfiguration::InMemory);
    let first  = config.queue_sibling("queue.sqlite").unwrap();
    let second = config.queue_sibling("queue.sqlite").unwrap();
    assert_eq!(first.estate_id, second.estate_id);
}

/// The parent's `residency_hint` is forwarded to the InMemory sibling.
/// `DiskBacked` is the non-default case, so the default cannot satisfy the
/// assertion by accident.
#[test]
fn inmemory_sibling_forwards_residency_hint() {
    let mut config =
        EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::InMemory);
    config.residency_hint = ResidencyHint::DiskBacked;
    let sibling = config.queue_sibling("queue.sqlite").unwrap();
    assert_eq!(sibling.residency_hint, ResidencyHint::DiskBacked);
}

// ─────────────────────────────────────────────────────────────────────────────
// PostgreSQL backend: not implemented, must fail loud
// ─────────────────────────────────────────────────────────────────────────────

/// The PostgreSQL queue-sibling branch is not implemented.
/// `queue_sibling` on a PostgreSQL estate must return `StorageError::FeatureGated`,
/// never silently produce a wrong or half-initialised config.
#[test]
fn postgresql_sibling_returns_feature_gated() {
    let config = EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: "postgresql://localhost/test".to_owned(),
            pool_size: 10,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 300.0,
        },
    );
    let result = config.queue_sibling("queue.sqlite");
    assert!(result.is_err(), "PostgreSQL queue_sibling must return an error");
    match result.unwrap_err() {
        StorageError::FeatureGated { feature } => {
            assert!(
                feature.contains("not implemented for the PostgreSQL backend")
                    && feature.contains("SQLite or InMemory"),
                "FeatureGated message must say the PostgreSQL backend does not implement it and name the supported alternatives, got: {feature}"
            );
        }
        other => panic!("expected StorageError::FeatureGated, got {other:?}"),
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Determinism: different filenames → different sibling IDs
// ─────────────────────────────────────────────────────────────────────────────

/// Two different filenames applied to the same parent produce different sibling
/// estate IDs, ensuring each named sibling is distinct.
#[test]
fn different_filenames_produce_different_ids() {
    let parent_id = uuid::Uuid::new_v4();
    let config = EstateConfiguration::new(
        parent_id,
        BackendConfiguration::Sqlite {
            path: "/tmp/e/estate.sqlite".to_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let q = config.queue_sibling("queue.sqlite").unwrap();
    let d = config.queue_sibling("drain.sqlite").unwrap();
    assert_ne!(q.estate_id, d.estate_id);
}

// codechi:test rit
//! A transaction block's handles are the storage's decorators over the
//! transaction's own handles (PERSISTENCEKIT_SPEC B-2a). A block that fails
//! rolls back every write it made through them, cached or plain: rows, blobs
//! and audit events.
//!
//! Runs on SQLite and InMemory; the PostgreSQL case runs only when
//! PERSISTENCEKIT_PG_URL names a reachable server (pool size 1: the block's
//! writes need no second connection), each estate in a database of its own.

use crate::common;

use common::{ScratchDir, TestDatabase};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    AuditEvent, BackendConfiguration, ColumnDeclaration, EstateCacheConfig, EstateConfiguration,
    IsolationLevel, PostgresStorage, SchemaDeclaration, SqliteStorage, Storage, StorageError,
    TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::Arc;
use substrate_types::hlc::HLC;
use uuid::Uuid;

#[derive(Clone, Copy, Debug)]
enum Backend {
    Sqlite,
    InMemory,
}

struct Fixture {
    // Dropped first, so the storage closes before its directory goes.
    storage: Arc<dyn Storage>,
    // SQLite only; removed as the fixture drops, pass or fail.
    _dir: Option<ScratchDir>,
}

fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "block-handle",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")],
            vec!["id".to_string()],
        )],
    )
}

fn fixture(backend: Backend, cached: bool) -> Fixture {
    let cache = if cached { EstateCacheConfig::new(true, 0, 2) } else { EstateCacheConfig::disabled() };
    let (storage, dir): (Arc<dyn Storage>, _) = match backend {
        Backend::Sqlite => {
            let dir = ScratchDir::new("block-handle");
            let path = dir.file("b.sqlite");
            let mut config = EstateConfiguration::new(
                Uuid::new_v4(),
                BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
            );
            config.cache_config = cache;
            (Arc::new(SqliteStorage::new(config).expect("open sqlite storage")), Some(dir))
        }
        Backend::InMemory => {
            let mut config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
            config.cache_config = cache;
            (Arc::new(InMemoryStorage::new(config)), None)
        }
    };
    storage.open(&schema()).expect("open schema");
    Fixture { storage, _dir: dir }
}

fn row(id: Uuid, val: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("val".to_string(), TypedValue::Text(val.into())),
    ])
}

fn val(rows: &dyn persistence_kit::RowStore, id: Uuid) -> Option<String> {
    let found = rows
        .query(
            "items",
            Some(&persistence_kit::StoragePredicate::Eq(
                persistence_kit::Column::new("items", "id"),
                TypedValue::Uuid(id),
            )),
            &[],
            Some(1),
            None,
        )
        .unwrap();
    match found.first().and_then(|r| r.get("val")) {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

fn audit_event(row_id: Uuid) -> AuditEvent {
    AuditEvent {
        event_id: Uuid::new_v4(),
        estate_uuid: Uuid::new_v4(),
        row_id,
        hlc: HLC { physical_time: 1_700_000_000_000, logical_count: 0, node_id: 7 },
        verb: "store".into(),
        before_adjective: None,
        before_operational: None,
        before_provenance: None,
        after_adjective: 1,
        after_operational: 2,
        after_provenance: 3,
        before_lattice_anchor: None,
        after_lattice_anchor: 0,
        before_lattice_qid: None,
        after_lattice_qid: 0,
        actor: "block".into(),
        reason: None,
    }
}

fn rolled_back() -> StorageError {
    StorageError::BackendError { underlying: "rolled back on purpose".into() }
}

/// Update an existing row, insert a new one, read back through the block's
/// handle, then fail: both writes roll back. Then the same update committed
/// is visible.
fn assert_block_rolls_back_and_commits(storage: &Arc<dyn Storage>, label: &str) {
    let (id, inserted) = (Uuid::new_v4(), Uuid::new_v4());
    storage.row_store().insert("items", row(id, "a")).unwrap();
    assert_eq!(val(storage.row_store().as_ref(), id).as_deref(), Some("a"));
    let mut seen_inside = None;
    let result = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let rows = txn.row_store();
        rows.update(
            "items",
            row(id, "b"),
            &persistence_kit::StoragePredicate::Eq(persistence_kit::Column::new("items", "id"), TypedValue::Uuid(id)),
        )?;
        rows.insert("items", row(inserted, "c"))?;
        seen_inside = val(rows.as_ref(), id);
        Err(rolled_back())
    });
    assert!(result.is_err(), "{label}");
    assert_eq!(seen_inside.as_deref(), Some("b"), "{label}: the block reads its own write");
    assert_eq!(val(storage.row_store().as_ref(), id).as_deref(), Some("a"), "{label}: update rolled back");
    assert_eq!(val(storage.row_store().as_ref(), inserted), None, "{label}: insert rolled back");

    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.row_store()
                .update(
                    "items",
                    row(id, "b"),
                    &persistence_kit::StoragePredicate::Eq(
                        persistence_kit::Column::new("items", "id"),
                        TypedValue::Uuid(id),
                    ),
                )
                .map(|_| ())
        })
        .unwrap();
    assert_eq!(val(storage.row_store().as_ref(), id).as_deref(), Some("b"), "{label}: commit visible");
}

#[test]
fn failed_block_rolls_back_its_row_writes_cached_and_plain() {
    for backend in [Backend::Sqlite, Backend::InMemory] {
        for cached in [true, false] {
            let fx = fixture(backend, cached);
            assert_block_rolls_back_and_commits(&fx.storage, &format!("{backend:?} cached={cached}"));
        }
    }
}

#[test]
fn failed_block_rolls_back_its_blob_and_audit_writes() {
    for backend in [Backend::Sqlite, Backend::InMemory] {
        let fx = fixture(backend, false);
        let audit_before = fx.storage.audit_log().count().unwrap();
        let result = fx.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.blob_store().put("block-handle", &[1, 2, 3])?;
            txn.audit_log().append(audit_event(Uuid::new_v4()))?;
            Err(rolled_back())
        });
        assert!(result.is_err());
        assert!(!fx.storage.blob_store().exists("block-handle").unwrap(), "{backend:?}: blob rolled back");
        assert_eq!(fx.storage.audit_log().count().unwrap(), audit_before, "{backend:?}: audit rolled back");
    }
}

// slow: live PostgreSQL test: it creates two databases of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_block_rolls_back_writes_through_its_handle_on_one_connection() {
    let Some(base) = common::pg_base_url("postgres block-handle case") else { return };
    for cached in [true, false] {
        // One database per pass: the database is the estate, and the second
        // pass must start from an empty one.
        let db = TestDatabase::create(&base);
        let mut config = EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Postgresql {
                connection_string: db.url().to_string(),
                pool_size: 1,
                connection_timeout_secs: 5.0,
                idle_timeout_secs: 30.0,
            },
        );
        if cached {
            config.cache_config = EstateCacheConfig::new(true, 0, 2);
        }
        let storage: Arc<dyn Storage> = Arc::new(PostgresStorage::new(config).expect("connect postgres"));
        storage.open(&schema()).expect("open schema");
        assert_block_rolls_back_and_commits(&storage, &format!("Postgres cached={cached}"));
        storage.close().expect("close postgres");
    }
}

/// PERSISTENCEKIT_SPEC B-2c on PostgreSQL, live: a block that catches a
/// duplicate-key error and writes again gets `TransactionEnded` for the
/// write and for the block, the second row is absent, and the storage stays
/// usable. Skipped without PERSISTENCEKIT_PG_URL, unless POSTGRES_TEST_REQUIRED
/// is "1", which fails it (`common::pg_base_url`).
#[test]
fn postgres_caught_duplicate_key_rolls_the_block_back() {
    let Some(db) = TestDatabase::from_env("postgres B-2c case") else { return };
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: db.url().to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(PostgresStorage::new(config).expect("connect postgres"));
    storage.open(&schema()).expect("open schema");
    let existing = Uuid::new_v4();
    let later = Uuid::new_v4();
    storage.row_store().insert("items", row(existing, "a")).expect("seed row");
    let result = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let rows = txn.row_store();
        let dup = rows.insert("items", row(existing, "dup"));
        assert!(dup.is_err() && !matches!(dup, Err(StorageError::TransactionEnded { .. })), "{dup:?}");
        let next = rows.insert("items", row(later, "b"));
        assert!(matches!(next, Err(StorageError::TransactionEnded { .. })), "{next:?}");
        Ok(())
    });
    assert!(matches!(result, Err(StorageError::TransactionEnded { .. })), "{result:?}");
    assert_eq!(val(storage.row_store().as_ref(), later), None);
    storage.row_store().insert("items", row(later, "c")).expect("storage usable afterwards");
}

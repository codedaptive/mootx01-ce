//! Setup for the foreign-write-gate tests: the backends, the fixture and its schema, rows and reads.

use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) enum Backend {
    Sqlite,
    InMemory,
}

pub(super) const BACKENDS: [Backend; 2] = [Backend::Sqlite, Backend::InMemory];

/// A storage under test and the temp directory it lives in (SQLite only),
/// removed on drop.
pub(super) struct Fixture {
    // Dropped first, so the storage closes before its directory goes.
    pub(super) storage: Arc<dyn Storage>,
    #[cfg(feature = "test-support")]
    pub(super) gate_waiter_count: Box<dyn Fn() -> usize>,
    // SQLite only; removed as the fixture drops, pass or fail.
    pub(super) _dir: Option<ScratchDir>,
}

pub(super) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "foreign-write-gate",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")],
            vec!["id".to_string()],
        )],
    )
}

pub(super) fn fixture(backend: Backend) -> Fixture {
    let fx = match backend {
        Backend::Sqlite => {
            let dir = ScratchDir::new("foreign-write-gate");
            let path = dir.file("gate.sqlite");
            let storage = Arc::new(SqliteStorage::new(EstateConfiguration::new(
                Uuid::new_v4(),
                BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
            ))
            .expect("open sqlite storage"));
            Fixture {
                storage: storage.clone(),
                #[cfg(feature = "test-support")]
                gate_waiter_count: Box::new(move || storage.gate_waiter_count()),
                _dir: Some(dir),
            }
        }
        Backend::InMemory => {
            let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
            Fixture {
                storage: storage.clone(),
                #[cfg(feature = "test-support")]
                gate_waiter_count: Box::new(move || storage.gate_waiter_count()),
                _dir: None,
            }
        }
    };
    fx.storage.open(&schema()).expect("open schema");
    fx
}

#[cfg(feature = "test-support")]
pub(super) fn await_waiters(fx: &Fixture, expected: usize) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        let count = (fx.gate_waiter_count)();
        if count == expected {
            return;
        }
        assert!(Instant::now() < deadline, "gate waiter count: expected {expected}, observed {count}");
        thread::yield_now();
    }
}

pub(super) fn row(id: Uuid, val: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("val".to_string(), TypedValue::Text(val.to_string())),
    ])
}

pub(super) fn val<T: std::ops::Deref>(storage: &T, id: Uuid) -> Option<String> where T::Target: Storage {
    let rows = storage
        .row_store()
        .query(
            "items",
            Some(&StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(id))),
            &[],
            Some(1),
            None,
        )
        .unwrap();
    match rows.first().and_then(|r| r.get("val")) {
        Some(TypedValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

pub(super) fn injected() -> StorageError {
    StorageError::BackendError { underlying: "injected failure".into() }
}

//! Shared setup for the savepoint isolation suite: the storage, the readers and the independent bracket.

use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, IsolationLevel, SchemaDeclaration, SqliteStorage,
    Storage, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};
use uuid::Uuid;
use crate::common;
use common::{ScratchDir, Scratched};

pub(super) fn await_foreign_bracket(storage: &SqliteStorage) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while storage.gate_waiter_count() != 1 {
        assert!(Instant::now() < deadline, "B must queue on A's transaction gate");
        thread::yield_now();
    }
}

pub(super) fn make_storage() -> Scratched<Arc<SqliteStorage>> {
    let scratch = ScratchDir::new("pk_sv01");
    let path = scratch.path().join("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open sqlite storage");
    let schema = SchemaDeclaration::new(
        "Sv01IsolationKit",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("name")],
            vec!["id".to_string()],
        )],
    );
    storage.open(&schema).expect("open schema");
    Scratched::new(Arc::from(storage), scratch)
}

pub(super) fn row(name: &str) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
    m.insert("name".into(), TypedValue::Text(name.into()));
    m
}

pub(super) fn names_in(storage: &SqliteStorage) -> Vec<String> {
    storage
        .row_store()
        .query("items", None, &[], None, None)
        .expect("query")
        .iter()
        .map(|r| match r.values.get("name") {
            Some(TypedValue::Text(s)) => s.clone(),
            _ => "?".into(),
        })
        .collect()
}

/// A read-only connection of its own on `storage`'s estate file. The estate
/// must be in WAL mode: there a reader sees only committed rows and does not
/// wait on the write lock A's open bracket holds.
pub(super) fn committed_reader(storage: &SqliteStorage) -> rusqlite::Connection {
    let BackendConfiguration::Sqlite { path, .. } = &storage.configuration().backend else {
        panic!("the estate is a SQLite file");
    };
    let reader = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("sqlite initialize")
        .expect("open the read-only reader");
    reader.busy_timeout(Duration::from_secs(5)).expect("reader busy timeout");
    let mode: String = reader
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .expect("read the journal mode");
    assert_eq!(mode, "wal", "the committed-data read needs a WAL estate");
    reader
}

/// How many committed rows named `name` the reader sees.
fn committed_count(reader: &rusqlite::Connection, name: &str) -> i64 {
    reader
        .query_row("SELECT count(*) FROM items WHERE name = ?1", [name], |r| r.get(0))
        .expect("count committed rows")
}

/// Run B's independent transaction. Returns its opening sequence number and,
/// when `a_last_row` names A's last committed write, how many committed rows
/// of that name `reader` saw as the first step of B's block. `start_after`
/// gates B until A's bracket is confirmed open.
///
/// The caller opens `reader` with `committed_reader` on the test thread before
/// B is spawned, so a reader that fails to open or validate fails the test
/// before any thread waits on `start_after`.
///
/// The read sees only committed WAL data, so it proves A had committed by the
/// time of the read, not at B's exact entry. A broken gate escapes it only if
/// it lets B in early and A's COMMIT lands in the few instructions between
/// B's entry and the read. A's wait for B to park at the gate
/// (`gate_waiter_count() == 1`) catches a B that never parks. Closing the gap
/// would need a bracket-closed event in the kit's sources.
pub(super) fn run_independent_bracket(
    storage: Arc<SqliteStorage>,
    reader: rusqlite::Connection,
    start_after: Arc<Barrier>,
    sequence: Arc<AtomicU64>,
    label: &'static str,
    a_last_row: Option<&'static str>,
) -> thread::JoinHandle<(u64, Option<i64>)> {
    thread::spawn(move || {
        start_after.wait();
        let mut opening = None;
        storage
            .transaction(IsolationLevel::Serializable, &mut |tx| {
                opening = Some((
                    sequence.fetch_add(1, Ordering::SeqCst),
                    a_last_row.map(|name| committed_count(&reader, name)),
                ));
                tx.row_store().insert("items", row(label)).map(|_| ())
            })
            .expect("B transaction");
        opening.expect("B's block ran")
    })
}

//! Lost-race tests for `seed_control_if_absent`.
//!
//! Each test sets `StatsStore::set_seed_hook` so that, when `seed_control_if_absent` reaches the
//! test's key, another handle inserts that key's row through a second rusqlite
//! connection to the same file. That happens after the fast-path read and before the
//! `BEGIN IMMEDIATE` transaction, so the transaction's re-check finds the row and the
//! seed's insert is skipped.
//!
use observer_sink::StatsStore;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// A temp database path, with its WAL and SHM sidecars, removed on drop.
struct TempDb {
    path: String,
}

impl TempDb {
    fn new() -> Self {
        let id = uuid::Uuid::new_v4();
        let path = std::env::temp_dir()
            .join(format!("observer-sink-seed-race-{id}.sqlite"))
            .to_string_lossy()
            .to_string();
        TempDb { path }
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.path);
        let _ = std::fs::remove_file(format!("{}-wal", self.path));
        let _ = std::fs::remove_file(format!("{}-shm", self.path));
    }
}

/// Open a raw connection to `path` with the default flags, through EstateEncryption's
/// recorded-initialisation gate (R-261, via PersistenceKit's `sqlite_open_v2`, which returns a
/// refusal as `StorageError`). A refused SQLite
/// initialisation fails the test here instead of being masked by the raw open.
fn open_gated(path: &str) -> rusqlite::Connection {
    persistence_kit::encryption::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("raw: SQLite initialisation was refused (R-261 recorded-initialisation gate)")
        .expect("raw: could not open DB")
}

/// Insert exactly one raw `control` row through a second connection to `path`.
/// The raw connection is autocommit and uses no SQLCipher key: the store's file is
/// plain SQLite here, as the conformance tests' raw connections assume.
fn insert_raw_control(path: &str, key: &str, value: &str) {
    let conn = open_gated(path);
    conn.execute("INSERT INTO control (key, value) VALUES (?1, ?2)", [key, value])
        .expect("raw: insert control row");
}

/// Read a raw `control` value by key, `None` when the row is absent.
fn read_raw_control(path: &str, key: &str) -> Option<String> {
    use rusqlite::OptionalExtension;
    let conn = open_gated(path);
    conn.query_row("SELECT value FROM control WHERE key = ?1", [key], |row| row.get(0))
        .optional()
        .expect("raw: control read")
}

/// Build a store at `db.path` whose seed hook inserts `(on_key, value)` as a raw row
/// when the seed reaches `on_key`. The returned counter counts hook firings, so a
/// test can show the race window was actually hit.
fn racing_store(
    db: &TempDb,
    on_key: &'static str,
    value: &'static str,
) -> (StatsStore, Arc<AtomicUsize>) {
    let mut store = StatsStore::new(&db.path).expect("StatsStore::new");
    let fired = Arc::new(AtomicUsize::new(0));
    let fired_in_hook = Arc::clone(&fired);
    let path = db.path.clone();
    store.set_seed_hook(Box::new(move |key: &str| {
        if key == on_key {
            fired_in_hook.fetch_add(1, Ordering::SeqCst);
            insert_raw_control(&path, on_key, value);
        }
    }));
    (store, fired)
}

#[test]
fn seed_race_r1_monitoring_lost_to_raw_insert_open_succeeds() {
    let db = TempDb::new();
    let (store, fired) = racing_store(&db, "monitoring", "1");

    store
        .open()
        .expect("open must not fail when another writer seeded monitoring first");
    store.close().expect("close");

    assert_eq!(fired.load(Ordering::SeqCst), 1, "the race window must be hit once");
    assert_eq!(read_raw_control(&db.path, "monitoring").as_deref(), Some("1"));
    assert_eq!(read_raw_control(&db.path, "monitoring_source"), None);
    assert_eq!(
        read_raw_control(&db.path, "retention_cutoff").as_deref(),
        Some("1970-01-01T00:00:00.000Z")
    );
}

/// R2: another writer inserts "retention_cutoff" with a real cutoff. The lost seed
/// must keep the winner's value and must not overwrite it with epoch zero.
/// monitoring and its source come from the normal fresh-estate seed.
#[test]
fn seed_race_r2_retention_cutoff_lost_keeps_winner_value() {
    let db = TempDb::new();
    let (store, fired) = racing_store(&db, "retention_cutoff", "2026-01-01T00:00:00.000Z");

    store
        .open()
        .expect("open must not fail when another writer seeded retention_cutoff first");
    store.close().expect("close");

    assert_eq!(fired.load(Ordering::SeqCst), 1, "the race window must be hit once");
    assert_eq!(
        read_raw_control(&db.path, "retention_cutoff").as_deref(),
        Some("2026-01-01T00:00:00.000Z")
    );
    assert_eq!(read_raw_control(&db.path, "monitoring").as_deref(), Some("1"));
    assert_eq!(
        read_raw_control(&db.path, "monitoring_source").as_deref(),
        Some("default")
    );
}

#[test]
fn seed_race_r3_monitoring_lost_to_off_row_keeps_off_and_source_absent() {
    let db = TempDb::new();
    let (store, fired) = racing_store(&db, "monitoring", "0");

    store
        .open()
        .expect("open must not fail when another writer seeded monitoring off first");
    store.close().expect("close");

    assert_eq!(fired.load(Ordering::SeqCst), 1, "the race window must be hit once");
    assert_eq!(read_raw_control(&db.path, "monitoring").as_deref(), Some("0"));
    assert_eq!(read_raw_control(&db.path, "monitoring_source"), None);
    assert_eq!(
        read_raw_control(&db.path, "retention_cutoff").as_deref(),
        Some("1970-01-01T00:00:00.000Z")
    );
}

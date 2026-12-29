// codechi:test rit
//! Recall time convergence on a fixture SQLite estate: every whole-second
//! `recall_trace.recalledAt` is rewritten in the millisecond form at the same
//! instant, millisecond rows and every other column are left, and a second
//! pass writes nothing. Swift twin: `RecallTimeConvergenceTests`.
use std::collections::BTreeMap;
use std::sync::Arc;

use genius_locus_kit_migrations::{converge_recall_trace_times, RecallTimeConvergenceError, RecallTimeConvergenceReport};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate, TypedValue};

// Per-test scratch directories removed on drop, pass or panic.
use crate::scratch;

/// A SQLite path in its own scratch directory; the directory, with the file's
/// `-wal` / `-shm` and every sibling the estate writes beside it, goes when
/// the value drops.
/// The last field is the guard: held for its drop, never read.
struct TempDb(std::path::PathBuf, #[allow(dead_code)] scratch::ScratchDir);
impl TempDb {
    fn new() -> Self { let dir = scratch::ScratchDir::new("recall-time-convergence"); Self(dir.join("estate.sqlite"), dir) }
}

fn storage(db: &TempDb) -> Arc<dyn Storage> {
    Arc::new(SqliteStorage::new(EstateConfiguration::new(uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: db.0.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap())
}

/// A trace row exactly as a build left it: `recalledAt` is the raw text that
/// build wrote (the SQLite writer stores `TypedValue::Text` as given).
fn seed(storage: &Arc<dyn Storage>, id: &str, recalled_at: &str) {
    storage.row_store().insert("recall_trace", BTreeMap::from([
        ("id".to_string(), TypedValue::Text(id.into())),
        ("target".into(), TypedValue::Text(format!("drawer-{id}"))),
        ("recalledAt".into(), TypedValue::Text(recalled_at.into())),
        ("score".into(), TypedValue::Float(0.5)),
        ("operationalBitmap".into(), TypedValue::Bitmap(1)),
        ("door".into(), TypedValue::Text("guess".into())),
        ("composition".into(), TypedValue::Null),
        ("laneRanks".into(), TypedValue::Null),
    ])).unwrap();
}

/// Rows whose stored text is still the whole-second shape.
fn whole_second_rows(storage: &Arc<dyn Storage>) -> usize {
    storage.row_store().count("recall_trace",
        Some(&StoragePredicate::LikePattern(Column::new("recall_trace", "recalledAt"), "____-__-__T__:__:__Z".into(), None))).unwrap()
}

/// Rows whose stored text is the millisecond shape.
fn millisecond_rows(storage: &Arc<dyn Storage>) -> usize {
    storage.row_store().count("recall_trace",
        Some(&StoragePredicate::LikePattern(Column::new("recall_trace", "recalledAt"), "____-__-__T__:__:__.___Z".into(), None))).unwrap()
}

/// A storage on the same file NOT opened with the LocusKit schema, as
/// `mootx01 upgrade` hands the pass: `recalledAt` reads as the stored text.
fn raw(db: &TempDb) -> Arc<dyn Storage> { storage(db) }

#[test]
fn whole_second_rows_become_milliseconds_and_a_second_pass_writes_nothing() {
    let db = TempDb::new();
    let storage = storage(&db);
    storage.open(&locus_kit::schema::schema()).unwrap();
    seed(&storage, "a", "2026-10-05T17:22:00Z");
    seed(&storage, "b", "1969-12-31T23:59:59Z");
    seed(&storage, "c", "2026-10-05T17:22:00.500Z");
    let before: BTreeMap<String, BTreeMap<String, TypedValue>> = rows(&storage);
    assert_eq!(whole_second_rows(&storage), 2);

    let report = converge_recall_trace_times(raw(&db), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(report, RecallTimeConvergenceReport { examined: 3, rewritten: 2, unreadable: 0 });
    assert_eq!(whole_second_rows(&storage), 0);
    assert_eq!(millisecond_rows(&storage), 3);
    // Same instants, same every other column (read through the schema).
    assert_eq!(rows(&storage), before);
    let a = &rows(&storage)["a"];
    assert_eq!(a["recalledAt"], TypedValue::Timestamp(1_791_220_920_000));

    // The next `mootx01 upgrade` hands the pass a fresh raw storage again.
    let again = converge_recall_trace_times(raw(&db), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(again, RecallTimeConvergenceReport { examined: 3, rewritten: 0, unreadable: 0 });
    assert_eq!(millisecond_rows(&storage), 3);
}

/// A stored text of the whole-second length that the reader refuses (a
/// lowercase `t`/`z`, hour 24; PERSISTENCEKIT_SPEC I-3) is left unchanged and
/// counted, and the valid row beside it is still rewritten: one refused row
/// never fails the step.
#[test]
fn a_refused_text_is_counted_and_never_stops_the_pass() {
    let db = TempDb::new();
    let storage = storage(&db);
    storage.open(&locus_kit::schema::schema()).unwrap();
    seed(&storage, "lower", "2026-10-05t17:22:00z");
    seed(&storage, "hour24", "2026-10-05T24:00:00Z");
    seed(&storage, "ok", "2026-10-05T17:22:00Z");
    let report = converge_recall_trace_times(raw(&db), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap();
    assert_eq!(report, RecallTimeConvergenceReport { examined: 3, rewritten: 1, unreadable: 2 });
    // Both refused texts are untouched (LIKE ignores case, so both still match).
    assert_eq!(whole_second_rows(&storage), 2);
    assert_eq!(millisecond_rows(&storage), 1);
    assert_eq!(converge_recall_trace_times(raw(&db), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(),
        RecallTimeConvergenceReport { examined: 3, rewritten: 0, unreadable: 2 });
}

/// Handed a storage opened with the LocusKit schema, the pass sees decoded
/// timestamps, not stored text. That is a caller error, raised before any
/// write, never a green report that rewrote nothing.
#[test]
fn a_schema_opened_storage_is_a_caller_error() {
    let db = TempDb::new();
    let storage = storage(&db);
    storage.open(&locus_kit::schema::schema()).unwrap();
    seed(&storage, "a", "2026-10-05T17:22:00Z");
    assert_eq!(converge_recall_trace_times(Arc::clone(&storage), Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())), Err(RecallTimeConvergenceError::SchemaOpenedStorage));
    assert_eq!(whole_second_rows(&storage), 1);
}

#[test]
fn an_estate_without_the_locuskit_schema_or_off_sqlite_has_nothing_to_do() {
    let db = TempDb::new();
    let empty = storage(&db);
    assert_eq!(converge_recall_trace_times(empty, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(), RecallTimeConvergenceReport::default());
    let memory: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    memory.open(&locus_kit::schema::schema()).unwrap();
    seed(&memory, "a", "2026-10-05T17:22:00Z");
    assert_eq!(converge_recall_trace_times(memory, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).unwrap(), RecallTimeConvergenceReport::default());
}

fn rows(storage: &Arc<dyn Storage>) -> BTreeMap<String, BTreeMap<String, TypedValue>> {
    storage.row_store().query("recall_trace", None, &[], None, None).unwrap().into_iter().map(|row| {
        let Some(TypedValue::Text(id)) = row.get("id") else { panic!("id") };
        (id.clone(), row.values.clone())
    }).collect()
}

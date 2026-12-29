// codechi:test zit
// bulk_write_tests.rs
//
// `Storage::with_bulk_writes` contract on the SQLite backend: the automatic WAL checkpoint is raised to a bound for
// the bracket (an enclosing deferred bracket's, else `BULK_WRITE_WAL_PAGES`), so
// a long pass keeps the log within the bound plus one transaction; ONE
// truncating checkpoint runs when the outermost bracket closes, brackets nest,
// and a failing body still restores the threshold. Backends without a WAL run
// the body unchanged.

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, IsolationLevel,
    SchemaDeclaration, SqliteStorage, Storage, StorageError, TableDeclaration, TypedValue,
};
use persistence_kit::sqlite::BULK_WRITE_WAL_PAGES;
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::common;

use common::{ScratchDir, Scratched};

const DEFAULT_PAGES: i64 = 1000;

/// An estate path in a scratch directory of its own, removed when the
/// returned guard drops (pass or fail).
fn scratch_path() -> Scratched<String> {
    let dir = ScratchDir::new("pk-bulkwrite");
    Scratched::new(dir.file("estate.sqlite"), dir)
}

fn open_storage(path: &str) -> SqliteStorage {
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    ))
    .expect("open sqlite storage");
    storage
        .open(&SchemaDeclaration::new(
            "BulkWriteTestKit",
            1,
            vec![TableDeclaration::new(
                "bulk",
                vec![ColumnDeclaration::text("row_id"), ColumnDeclaration::text("payload")],
                vec!["row_id".to_string()],
            )],
        ))
        .expect("open schema");
    storage
}

fn wal_bytes(path: &str) -> u64 {
    std::fs::metadata(format!("{path}-wal")).map(|m| m.len()).unwrap_or(0)
}

/// Commit `transactions` transactions of `rows` 4 KB rows each.
fn write_commits(storage: &SqliteStorage, transactions: usize, rows: usize, tag: &str) {
    let blob = "x".repeat(4096);
    for t in 0..transactions {
        storage
            .transaction(IsolationLevel::Serializable, &mut |txn| {
                for r in 0..rows {
                    let mut values = BTreeMap::new();
                    values.insert("row_id".to_string(), TypedValue::Text(format!("{tag}-{t}-{r}")));
                    values.insert("payload".to_string(), TypedValue::Text(blob.clone()));
                    txn.row_store().insert("bulk", values)?;
                }
                Ok(())
            })
            .expect("transaction");
    }
}

#[test]
fn commits_inside_the_bracket_checkpoint_at_the_bulk_bound_and_one_checkpoint_ends_it() {
    let path = scratch_path();
    let storage = open_storage(&path);
    assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), DEFAULT_PAGES);

    let mut inside_wal = 0;
    storage
        .with_bulk_writes(&mut || {
            // 40 x 100 x 4 KB = ~16 MB of WAL, four times the default threshold and under the
            // bulk bound.
            write_commits(&storage, 40, 100, "a");
            assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), BULK_WRITE_WAL_PAGES);
            inside_wal = wal_bytes(&path);
            Ok(())
        })
        .expect("bulk pass");
    assert!(inside_wal > 3 * DEFAULT_PAGES as u64 * 4096, "the log grew past the default threshold: {inside_wal}");
    assert_eq!(storage.bulk_write_checkpoint_count(), 1, "exactly one checkpoint, at the end");
    assert_eq!(wal_bytes(&path), 0, "the end-of-pass checkpoint truncated the log");
    assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), DEFAULT_PAGES);
}

#[test]
fn nested_brackets_checkpoint_once_at_the_outermost_edge() {
    let path = scratch_path();
    let storage = open_storage(&path);
    storage
        .with_bulk_writes(&mut || {
            storage.with_bulk_writes(&mut || {
                write_commits(&storage, 2, 5, "n");
                Ok(())
            })?;
            // The inner bracket closing leaves the bulk bound in place.
            assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), BULK_WRITE_WAL_PAGES);
            assert_eq!(storage.bulk_write_checkpoint_count(), 0);
            Ok(())
        })
        .expect("bulk pass");
    assert_eq!(storage.bulk_write_checkpoint_count(), 1);
    assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), DEFAULT_PAGES);
}

#[test]
fn a_failing_body_still_restores_the_policy_and_keeps_its_own_error() {
    let path = scratch_path();
    let storage = open_storage(&path);
    let result = storage.with_bulk_writes(&mut || {
        write_commits(&storage, 2, 5, "f");
        Err(StorageError::BackendError { underlying: "boom".to_string() })
    });
    assert!(matches!(result, Err(StorageError::BackendError { ref underlying }) if underlying == "boom"));
    assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), DEFAULT_PAGES);
    assert_eq!(storage.bulk_write_checkpoint_count(), 1);
    let count = storage.row_store().count("bulk", None).expect("count");
    assert_eq!(count, 10, "committed work survives the failure");
    // The failed bracket closed: a later one opens at the bulk bound, writes,
    // and ends with its own checkpoint.
    storage
        .with_bulk_writes(&mut || {
            write_commits(&storage, 1, 5, "g");
            assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), BULK_WRITE_WAL_PAGES);
            Ok(())
        })
        .expect("later bulk pass");
    assert_eq!(storage.bulk_write_checkpoint_count(), 2);
    assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), DEFAULT_PAGES);
    assert_eq!(storage.row_store().count("bulk", None).expect("count"), 15);
}

/// A bulk pass that writes four times its bound never lets the log file past the bound plus one
/// transaction: SQLite checkpoints at the bound and the next commit restarts the log. The bound
/// here is an enclosing deferred bracket's 1000 pages (4 MB), so the pass stays small; the bulk
/// bound alone (`BULK_WRITE_WAL_PAGES`) behaves the same at 128 MB.
#[test]
fn a_long_bulk_pass_keeps_the_log_within_its_bound() {
    let path = scratch_path();
    let storage = open_storage(&path);
    let bound = DEFAULT_PAGES as u64 * 4096;
    let mut peak = 0u64;
    storage.with_deferred_checkpoints(DEFAULT_PAGES, &mut || {
        storage.with_bulk_writes(&mut || {
            // 40 commits of ~400 KB: ~16 MB through a 4 MB bound.
            for t in 0..40 {
                write_commits(&storage, 1, 100, &format!("l{t}"));
                peak = peak.max(wal_bytes(&path));
            }
            Ok(())
        })
    }).expect("bulk pass");
    assert!(peak > bound / 2, "the pass wrote enough to reach the bound: {peak} bytes");
    assert!(peak < bound + 2 * 1024 * 1024, "the log stayed within the bound plus one transaction: {peak} bytes");
    assert_eq!(wal_bytes(&path), 0, "the end-of-pass checkpoint truncated the log");
    assert_eq!(storage.row_store().count("bulk", None).expect("count"), 40 * 100);
}

#[test]
fn in_memory_backend_runs_the_body_unchanged() {
    let storage = InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    ));
    let mut ran = false;
    storage.with_bulk_writes(&mut || { ran = true; Ok(()) }).expect("pass");
    assert!(ran);
}

// Deferred-checkpoint bracket (`Storage::with_deferred_checkpoints`).

#[test]
fn deferred_bracket_raises_the_threshold_and_restores_it() {
    let path = scratch_path();
    let storage = open_storage(&path);
    assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), DEFAULT_PAGES);
    storage.with_deferred_checkpoints(32_768, &mut || {
        assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), 32_768);
        // Nested: the outermost bracket's threshold holds.
        storage.with_deferred_checkpoints(5_000, &mut || {
            assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), 32_768);
            Ok(())
        })?;
        // A bulk-write bracket opened inside takes the deferred bound, and hands the deferred
        // threshold back when it closes.
        storage.with_bulk_writes(&mut || {
            assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), 32_768);
            Ok(())
        })?;
        assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), 32_768);
        Ok(())
    }).unwrap();
    assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), DEFAULT_PAGES);
    // A failing body still restores the default.
    let failed = storage.with_deferred_checkpoints(32_768, &mut || Err(StorageError::BackendError { underlying: "boom".into() }));
    assert!(failed.is_err());
    assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), DEFAULT_PAGES);
    // A threshold below the default never lowers it.
    storage.with_deferred_checkpoints(10, &mut || {
        assert_eq!(storage.wal_autocheckpoint_pages().unwrap(), DEFAULT_PAGES);
        Ok(())
    }).unwrap();
}

#[test]
fn deferred_commits_stay_readable_and_the_wal_stays_bounded() {
    let path = scratch_path();
    let storage = open_storage(&path);
    storage.with_deferred_checkpoints(2_000, &mut || {
        write_commits(&storage, 40, 25, "d");
        // Another connection reads every committed row while the bracket is open.
        let reader = open_storage(&path);
        assert_eq!(reader.row_store().count("bulk", None).unwrap(), 1_000);
        Ok(())
    }).unwrap();
    // 1,000 4 KB rows is about 2,000 pages: past the 2,000-page bound the automatic checkpoint
    // ran inside the bracket, so the WAL never held the whole run (4 KB frames plus 24-byte headers).
    assert!(wal_bytes(&path) < 2_600 * (4096 + 24), "WAL {} bytes", wal_bytes(&path));
}

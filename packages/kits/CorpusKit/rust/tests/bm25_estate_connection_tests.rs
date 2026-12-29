// codechi:test rit
//! bm25_estate_connection_tests.rs — the BM25 postings share the estate's
//! connection, so a long estate transaction makes a keyword write WAIT, never
//! fail.
//!
//! The postings (`iix_termfreqs`, `iix_doclens`) live in the estate database.
//! They are written through the estate `Storage`, whose transaction
//! coordinator serializes every writer on its one connection with no timeout.
//! A second connection on the same file is arbitrated only by SQLite's busy
//! timeout: while one connection holds the file write lock past that timeout,
//! the other's write fails with SQLITE_BUSY ("database is locked"). That is
//! The failure this guards against: a keyword slice held the lock on a
//! second connection past the 5 s timeout and an import's capture window on
//! the estate connection was refused.
//!
//! The test holds a write transaction open on the estate storage (the shape
//! of a capture window) for longer than the estate's busy timeout, and runs a
//! keyword-only reindex from another thread meanwhile. Through the estate
//! connection the reindex waits for the commit and succeeds; through a second
//! connection it fails with "database is locked" once the timeout lapses.

use corpus_kit::{CorpusContentEngine, EmbeddingModelConfig};
use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, IsolationLevel,
    SchemaDeclaration, SqliteStorage, Storage, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use uuid::Uuid;

/// The estate's busy timeout. Short, so the second-connection failure shows
/// up quickly; the estate transaction below is held for five times this.
const BUSY_TIMEOUT_SECS: f64 = 0.05;

/// How long the estate transaction holds the write lock: five times the busy
/// timeout, as a capture window holds it past the 5 s production timeout. What
/// the test needs is the ratio, not the length: a hold past the timeout makes a
/// second-connection write fail, so a reindex that returns Ok after at least
/// `HOLD / 2` waited on the estate connection. Five times leaves more than a 4x
/// margin over the timeout.
const HOLD: Duration = Duration::from_millis(250);

/// RAII temp-dir cleanup.
struct TempDir(std::path::PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn sqlite_estate() -> (Arc<dyn Storage>, TempDir) {
    let dir = std::env::temp_dir().join(format!("bm25-estate-conn-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("estate.sqlite").to_string_lossy().into_owned();
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: BUSY_TIMEOUT_SECS },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open sqlite"));
    (storage, TempDir(dir))
}

/// A table the lock-holding transaction writes to, standing in for the
/// capture window's rows. Owned by this test so it touches no kit table.
fn holder_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "Bm25EstateConnectionTestHolder",
        1,
        vec![TableDeclaration::new(
            "lock_holder_rows",
            vec![ColumnDeclaration::text("id")],
            vec!["id".to_string()],
        )],
    )
}

#[test]
fn keyword_reindex_waits_for_an_open_estate_transaction_instead_of_failing() {
    let (storage, _dir) = sqlite_estate();
    storage.migrate(&holder_schema()).expect("holder schema");
    let engine = CorpusContentEngine::standalone_on(
        Arc::clone(&storage),
        vec![EmbeddingModelConfig::Deterministic],
    )
    .expect("standalone engine");
    let documents = [
        ("doc-a", "the quick brown fox jumps over the lazy dog"),
        ("doc-b", "a capture window holds the estate write lock"),
        ("doc-c", "keyword postings share the estate connection"),
    ];
    for (id, text) in documents {
        engine.ingest(text, id, 1_000).expect("ingest");
    }

    // Hold a write transaction on the estate connection from another thread,
    // past the busy timeout. The transaction writes first, so it owns the file
    // write lock for the whole hold.
    let (held_tx, held_rx) = mpsc::channel::<()>();
    let holder_storage = Arc::clone(&storage);
    let holder = std::thread::spawn(move || {
        holder_storage
            .transaction(IsolationLevel::Serializable, &mut |txn| {
                let mut values = BTreeMap::new();
                values.insert("id".to_string(), TypedValue::Text("window-1".into()));
                txn.row_store().insert("lock_holder_rows", values)?;
                held_tx.send(()).expect("signal held");
                std::thread::sleep(HOLD);
                Ok(())
            })
            .expect("holder transaction commits");
    });
    held_rx.recv().expect("holder took the write lock");

    let started = Instant::now();
    let result = engine.reindex_keywords();
    let waited = started.elapsed();
    holder.join().expect("holder thread");

    let report = result.unwrap_or_else(|error| {
        panic!(
            "a keyword write must wait for the estate transaction, not fail \
             (failed after {waited:?}): {error:?}"
        )
    });
    assert_eq!(report.reindexed, documents.len());
    assert_eq!(report.missing, 0);
    // It waited for the holder's commit rather than racing it.
    assert!(
        waited >= HOLD / 2,
        "the reindex ran while the estate transaction was still open ({waited:?})"
    );
    // The postings are visible to a query after the wait.
    assert_eq!(engine.bm25_top_k("estate connection", 3).expect("bm25").len(), 2);
}

// codechi:test rit
//! The chunk clock: every chunk an estate persists carries an HLC stamp that no other
//! chunk in that estate shares.
//!
//! The CorpusKit spec says each emitted chunk carries an HLC drawn in order from the
//! supplied generator. A generator's `send` only moves forward, so two draws from one
//! generator never return the same (physical, logical, node) triple. Writes to one
//! estate must therefore draw from one shared sequence, even when they land at the same
//! `now_millis`.
//!
//! These tests drive the public ingest surface over a real SQLite estate, then read back
//! the persisted rows. The estate stores each stamp at full width (physical_time, logical_count,
//! node_id) and in the packed hlc column; equality is checked on `HLC::packed`, the form the
//! packed column keeps. Each test writes to one estate at one fixed instant, which is the
//! case where a stamp collision shows up: a later write at the same physical time must
//! still draw a later stamp.
//!
//! `NOW_MILLIS` sits below 2^40 ms. `HLC::packed` keeps only the low 40 bits of the physical
//! time, so a later instant could truncate a real difference out of the compared value.
//!
//! Each test holds `shared_lock()`. Ingest emits corpuskit.ingest.* metrics, and the
//! telemetry tests, which hold the lock exclusively, read a capturing sink that this would
//! otherwise reach.

use corpus_kit::{BundleStore, Corpus, EmbeddingModelConfig};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Barrier};
use uuid::Uuid;

use crate::serial::shared_lock;

/// The instant every ingest in this file names. Below 2^40 ms, so the packed stamp holds
/// the whole physical time (see the module doc).
const NOW_MILLIS: i64 = 1_000_000;

/// A per-test scratch directory, removed when the test ends, pass or fail.
struct ScratchDir(PathBuf);

impl ScratchDir {
    /// A fresh, empty directory under the system temp dir. The UUID keeps parallel tests
    /// from sharing one database file.
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("corpuskit-chunk-clock-{tag}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create scratch directory");
        ScratchDir(dir)
    }

    /// The estate database file inside the scratch directory.
    fn database(&self) -> PathBuf {
        self.0.join("estate.sqlite3")
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Open the estate file in `scratch` as a new SQLite storage instance. Each call returns a
/// distinct instance; a test shares one by cloning its Arc.
fn open_estate(scratch: &ScratchDir) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.database().to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("open sqlite estate"));
    storage
}

/// A Corpus over `storage` with the deterministic embedding model. Clones the Arc, so every
/// Corpus opened here sits on the same storage instance.
fn open_corpus(storage: &Arc<dyn Storage>) -> Corpus {
    Corpus::open(Arc::clone(storage), EmbeddingModelConfig::Deterministic).expect("open corpus")
}

/// Every chunk the estate holds, as (source_id, packed HLC stamp).
fn persisted_stamps(storage: &Arc<dyn Storage>) -> Vec<(String, u64)> {
    let store = BundleStore::open(Arc::clone(storage)).expect("open bundle store over the estate");
    store
        .all_chunks(None)
        .expect("read every persisted chunk")
        .into_iter()
        .map(|chunk| (chunk.source_id.clone(), chunk.hlc.packed()))
        .collect()
}

/// Panic unless the estate holds exactly `expected` chunks and no two of them share a packed
/// HLC stamp. The count check keeps an empty read from passing the distinctness check
/// vacuously. `context` names the scenario in the failure message.
fn assert_distinct_stamps(storage: &Arc<dyn Storage>, expected: usize, context: &str) {
    let stamps = persisted_stamps(storage);
    assert_eq!(
        stamps.len(),
        expected,
        "{context}: wrong number of persisted chunks"
    );

    let mut sources_by_stamp: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    for (source_id, packed) in stamps {
        sources_by_stamp.entry(packed).or_default().push(source_id);
    }
    let shared: Vec<String> = sources_by_stamp
        .iter()
        .filter(|(_, sources)| sources.len() > 1)
        .map(|(packed, sources)| format!("stamp {packed:#018x} on sources {sources:?}"))
        .collect();
    assert!(
        shared.is_empty(),
        "{context}: chunks persisted with equal HLC stamps: {}",
        shared.join("; ")
    );
}

/// Two ingests on one Corpus at one instant file two chunks with different stamps.
#[test]
fn two_ingests_at_one_instant_never_persist_equal_chunk_stamps() {
    let _guard = shared_lock();
    let scratch = ScratchDir::new("one-corpus");
    let storage = open_estate(&scratch);
    let corpus = open_corpus(&storage);

    corpus
        .ingest("Alpha document, first ingest.", "doc-alpha", NOW_MILLIS)
        .expect("first ingest");
    corpus
        .ingest("Beta document, second ingest.", "doc-beta", NOW_MILLIS)
        .expect("second ingest");

    assert_distinct_stamps(&storage, 2, "two ingests at one instant on one Corpus");
}

/// Two Corpus instances over one estate storage, one ingest each at one instant, file
/// chunks with different stamps. The estate's stamp sequence is shared across instances,
/// not kept per Corpus.
#[test]
fn two_corpus_instances_on_one_estate_never_persist_equal_stamps() {
    let _guard = shared_lock();
    let scratch = ScratchDir::new("two-corpora");
    let storage = open_estate(&scratch);
    let first = open_corpus(&storage);
    let second = open_corpus(&storage);

    first
        .ingest("First corpus document.", "doc-first", NOW_MILLIS)
        .expect("ingest through the first corpus");
    second
        .ingest("Second corpus document.", "doc-second", NOW_MILLIS)
        .expect("ingest through the second corpus");

    assert_distinct_stamps(&storage, 2, "two Corpus instances over one estate");
}

/// A Corpus reopened over the same storage instance continues the estate's stamp sequence.
/// An ingest after the reopen, at the instant the first ingest used, files a stamp distinct
/// from the stamp already persisted.
#[test]
fn reopened_corpus_continues_the_estate_sequence() {
    let _guard = shared_lock();
    let scratch = ScratchDir::new("reopen");
    let storage = open_estate(&scratch);

    let before = open_corpus(&storage);
    before
        .ingest("Document filed before the reopen.", "doc-before", NOW_MILLIS)
        .expect("ingest before the reopen");
    drop(before);

    let after = open_corpus(&storage);
    after
        .ingest("Document filed after the reopen.", "doc-after", NOW_MILLIS)
        .expect("ingest after the reopen");

    assert_distinct_stamps(&storage, 2, "a reopened Corpus over one estate");
}

/// Four threads ingest through one shared Corpus, released together at one instant. Every
/// chunk they file carries a different stamp. A barrier releases the writers at once, with
/// no sleep, so they contend for the shared Corpus as closely as the scheduler allows.
#[test]
fn concurrent_ingests_on_one_corpus_never_persist_equal_stamps() {
    const WRITERS: usize = 4;

    let _guard = shared_lock();
    let scratch = ScratchDir::new("concurrent");
    let storage = open_estate(&scratch);
    let corpus = open_corpus(&storage);
    let start = Barrier::new(WRITERS);

    std::thread::scope(|scope| {
        for writer in 0..WRITERS {
            let corpus = &corpus;
            let start = &start;
            scope.spawn(move || {
                let text = format!("Writer {writer} filed this sentence.");
                let source = format!("doc-writer-{writer}");
                start.wait();
                corpus
                    .ingest(&text, &source, NOW_MILLIS)
                    .expect("concurrent ingest");
            });
        }
    });

    assert_distinct_stamps(
        &storage,
        WRITERS,
        "four concurrent ingests through one Corpus",
    );
}

/// One `ingest` and one `ingest_batch` at one instant, on one estate, file chunks with
/// different stamps. The batch carries two items, so the batch also has to keep its own
/// items apart, not only apart from the single-item write.
#[test]
fn batch_and_single_ingest_paths_never_persist_equal_stamps() {
    let _guard = shared_lock();
    let scratch = ScratchDir::new("batch-single");
    let storage = open_estate(&scratch);
    let corpus = open_corpus(&storage);

    corpus
        .ingest("Single path document.", "doc-single", NOW_MILLIS)
        .expect("single ingest");

    // Each item is (text, source_id, now_millis), the shape `ingest_batch` takes.
    let batch: Vec<(String, String, i64)> = vec![
        ("Batch path first document.".to_string(), "doc-batch-1".to_string(), NOW_MILLIS),
        ("Batch path second document.".to_string(), "doc-batch-2".to_string(), NOW_MILLIS),
    ];
    corpus.ingest_batch(&batch).expect("batch ingest");

    assert_distinct_stamps(&storage, 3, "one single ingest and one two-item batch at one instant");
}

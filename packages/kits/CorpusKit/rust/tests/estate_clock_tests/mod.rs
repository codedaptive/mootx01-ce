// Estate clock tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup estate_clock_tests's child test modules share; one file keeps the helpers they share.
//! The estate chunk clock, driven through the public Corpus, BundleStore and chunker surfaces
//! (CORPUSKIT_SPEC I-26; S-167).
//!
//! `chunk_clock_tests.rs` covers one-instant uniqueness across the ingest paths. This module covers
//! three other behaviours of the same clock:
//!
//! - Seeding. A Corpus reads the chronologically latest persisted stamp when it opens, from the
//!   full-width `physical_time` and `logical_count` columns. Packed order is (node, logical,
//!   physical-low-40), so an earlier row with a higher logical count packs above a later row. The
//!   seed must follow the (physical, logical) pair, across the 2^40 ms boundary (2004-11-03) too.
//!   Seeding never fails and never lifts or wraps a stored value: a negative physical row is
//!   dropped, a negative logical count clamps to 0, and anything else is used as stored.
//! - Serial and sharded import. Over the same seed they assign identical stamps, per (source,
//!   chunk offset), including on items that file three chunks. Both runs go through the public
//!   `ingest_batch_import`, which takes its serial body on every non-SQLite estate and its sharded
//!   body on SQLite: the serial run is on an InMemory estate, the sharded run on a scratch SQLite
//!   estate. The comparison is cross-backend and stays valid because it compares decoded values:
//!   each chunk's HLC read back through BundleStore per (source, offset), and the chunk counts.
//!   The InMemory store answers the per-item `chunks` read by `source_id` from the declared
//!   `idx_chunks_source` and the `corpus_metadata` upsert conflict lookup from its column index,
//!   so the serial body is no slower there than on SQLite.
//! - Logical carry. The public `chunk`, given a caller-owned generator, carries past the 16-bit
//!   packed logical field, and the stamps on either side of the carry persist distinct through
//!   BundleStore on SQLite. The carry is reached from a generator seeded two stamps below it, not
//!   by drawing 65,538 stamps.
//!
//! SQLite reopen across 2^40 ms, at a present-day instant and below both are exercised through
//! public ingest and persisted reads. The seed-selection and shared clock vectors and the
//! crate-private clock's state machine live in the crate tests. Two gates sit here too: a clock
//! seeded at the true top refuses its first send, and a reopened clock continues after the
//! largest stored stamp.
//!
//! Each test that ingests or files chunks holds `shared_lock()`, as the chunk clock tests do: the
//! ingest paths and `BundleStore::insert` emit corpuskit.ingest.* metrics, which the telemetry
//! tests count while they hold the lock exclusively.

use corpus_kit::chunker::{chunk, chunk_with_default_hlc, ChunkerConfiguration};
use corpus_kit::{
    erasure_uuid, BundleStore, Chunk, Corpus, CorpusErasureStore, CorpusInboundSyncStorage, CorpusKitError,
    EmbeddingModelConfig,
};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage, TypedValue};
use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use substrate_types::hlc::{HLCGenerator, HLC};
use uuid::Uuid;

use crate::serial::shared_lock;
mod stamp_fixtures;
use stamp_fixtures::*;

/// The earlier instant of the seed fixture. Both instants are below 2^40 ms, so the packed stamp
/// keeps the whole physical time (see `HLC::packed`).
const EARLIER_MILLIS: i64 = 2_000_000;
/// The later instant of the seed fixture, 1,000,000 ms after `EARLIER_MILLIS`. The earlier row
/// carries logical count 5, which sits in packed bits 40..56. That field outweighs a physical
/// difference below 2^40, so the earlier row packs above the later row.
const LATER_MILLIS: i64 = 3_000_000;

/// A per-test scratch directory, removed when the test ends, pass or fail.
struct ScratchDir(PathBuf);

impl ScratchDir {
    /// A fresh, empty directory under the system temp dir. The UUID keeps parallel tests from
    /// sharing one database file or one shard directory.
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("corpuskit-estate-clock-{tag}-{}", Uuid::new_v4()));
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

/// Open a fresh SQLite estate in `scratch`. Each call returns a new storage instance.
fn open_sqlite_estate(scratch: &ScratchDir) -> Arc<dyn Storage> {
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

/// Open a fresh InMemory estate. Typed rows that SQLite's packed column cannot hold (a negative
/// physical time, a logical count past 16 bits) are only storable here.
fn open_in_memory_estate() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(config));
    storage
}

/// A Corpus over `storage` with the deterministic embedding model. Clones the Arc, so every
/// Corpus opened here sits on the same storage instance.
fn open_corpus(storage: &Arc<dyn Storage>) -> Corpus {
    Corpus::open(Arc::clone(storage), EmbeddingModelConfig::Deterministic).expect("open corpus")
}

/// Every chunk the estate holds, as (source_id, decoded HLC).
fn persisted_stamps(storage: &Arc<dyn Storage>) -> Vec<(String, HLC)> {
    let store = BundleStore::open(Arc::clone(storage)).expect("open bundle store over the estate");
    store
        .all_chunks(None)
        .expect("read every persisted chunk")
        .into_iter()
        .map(|persisted| (persisted.source_id, persisted.hlc))
        .collect()
}

/// The persisted stamps keyed by source, for fixtures that file one chunk per source. Panics if
/// a source holds more than one chunk; the import fixtures with multi-chunk items use
/// `stamps_by_source_and_offset` instead.
fn stamps_by_source(storage: &Arc<dyn Storage>) -> BTreeMap<String, HLC> {
    let mut by_source = BTreeMap::new();
    for (source_id, hlc) in persisted_stamps(storage) {
        let previous = by_source.insert(source_id.clone(), hlc);
        assert!(previous.is_none(), "source {source_id} persisted more than one chunk");
    }
    by_source
}

/// Panic unless the estate holds exactly `expected` chunks and no two of them share a packed HLC
/// stamp. The count check keeps an empty read from passing the distinctness check vacuously.
/// `context` names the scenario in the failure message.
fn assert_distinct_stamps(storage: &Arc<dyn Storage>, expected: usize, context: &str) {
    let stamps = persisted_stamps(storage);
    assert_eq!(stamps.len(), expected, "{context}: wrong number of persisted chunks");

    let mut sources_by_stamp: BTreeMap<u64, Vec<String>> = BTreeMap::new();
    for (source_id, hlc) in stamps {
        sources_by_stamp.entry(hlc.packed()).or_default().push(source_id);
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

/// A chunk with a caller-chosen stamp. BundleStore callers own the stamps they pass (CORPUSKIT_SPEC
/// I-26), so this is how a test puts a known persisted state under an estate.
fn seeded_chunk(source_id: &str, text: &str, hlc: HLC) -> Chunk {
    Chunk::content_addressed(source_id, 0, text.chars().count(), text, hlc, BTreeMap::new())
}

/// The instant `file_chunks` files its chunks at. `created_at` is the only field it sets, and no
/// assertion here reads it.
const FILED_MILLIS: i64 = 1_000_000;

/// File `chunks` through BundleStore on `storage`, and check that every one is new. Seeds are filed
/// before a Corpus opens over the estate, so the Corpus reads them as persisted state.
fn file_chunks(storage: &Arc<dyn Storage>, chunks: &[Chunk]) {
    let store = BundleStore::open(Arc::clone(storage)).expect("open bundle store");
    let inserted = store.insert(chunks, FILED_MILLIS).expect("file chunks through BundleStore");
    assert_eq!(inserted.len(), chunks.len(), "every filed chunk must be new");
}

/// Prefix the sharded import sweeps from its estate's directory before it starts (`import-shard-`,
/// the estate database stem `estate`, then `-`; see `ingest_batch_import_sharded` in
/// `rust/src/corpus/ingest_batch_import_sharded.rs`). A file planted under this name is deleted
/// by the sharded body, which is how a test checks that a SQLite estate's import ran the sharded
/// path.
const SHARD_SWEEP_PROBE: &str = "import-shard-estate-sweep-probe.sqlite3";

/// Plant the sweep probe in `scratch`, beside the estate database.
fn plant_shard_sweep_probe(scratch: &ScratchDir) -> PathBuf {
    let probe = scratch.0.join(SHARD_SWEEP_PROBE);
    std::fs::write(&probe, b"stale shard stand-in").expect("plant the sweep probe");
    probe
}

/// Gate G4's raw-row seam with a caller-chosen logical count at physical_time = i64::MAX.
/// The packed hlc column holds an ordinary valid value, since it is kept for de-duplication only.
/// BundleStore::open applies the chunks schema before the direct storage write.
fn write_raw_top_row(storage: &Arc<dyn Storage>, logical: i32) {
    BundleStore::open(Arc::clone(storage)).expect("open bundle store (chunks schema)");
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("id".into(), TypedValue::Uuid(Uuid::new_v4()));
    values.insert("source_id".into(), TypedValue::Text("raw-top".into()));
    values.insert("start_offset".into(), TypedValue::Int(0));
    values.insert("length".into(), TypedValue::Int(3));
    values.insert("text".into(), TypedValue::Text("top".into()));
    values.insert("hlc".into(), TypedValue::Hlc(HLC::new(1_000, 0, 1)));
    values.insert("physical_time".into(), TypedValue::Int(i64::MAX));
    values.insert("logical_count".into(), TypedValue::Int(i64::from(logical)));
    values.insert("node_id".into(), TypedValue::Int(1));
    values.insert("metadata".into(), TypedValue::Json(b"{}".to_vec()));
    values.insert("created_at".into(), TypedValue::Timestamp(FILED_MILLIS));
    values.insert("ext".into(), TypedValue::Null);
    storage.row_store().insert("chunks", values).expect("write the raw top row");
}

mod seeding_and_reopen;
mod seed_top_and_raise;
mod typed_rows;
mod import_stamps;
mod logical_carry;

//! The S-249 re-add identities and the S-256 fence past the bind limit, each on a real SQLite
//! estate, with a Federation engine where the gate needs one.

use corpus_kit::{
    BundleStore, Chunk, Corpus, CorpusErasureStore, CorpusInboundSyncStorage, CorpusKitSync, EmbeddingModelConfig,
};
use convergence_kit::{fed_outbound_fence_entries, FederationRelay, FederationSyncEngine, LocalIdentity, Relay};
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, IsolationLevel, SqliteStorage, Storage, StorageError,
    StoragePredicate, TypedValue,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use substrate_types::hlc::HLC;
use uuid::Uuid;

use crate::serial::shared_lock;

#[path = "corpus_erasure_vector_read_tests.rs"]
mod corpus_erasure_vector_read_tests;

type Row = BTreeMap<String, TypedValue>;

const SOURCE_S: &str = "source-S";
const SOURCE_T: &str = "source-T";
const ZONE: &str = "zone-phase-b";

/// The chunk namespace (`chunk.rs` NAMESPACE). It does not change.
const CHUNK_NAMESPACE: &str = "d6f3a1b2-7c84-4e5f-9a0b-1c2d3e4f5061";

const TEXT_X: &str = "zebrafish archive notes kept for the record.";
/// Long, with one query word, so it ranks after the dense text.
const TEXT_T_PADDED: &str =
    "zebrafish gardening notes with a long list of unrelated words that pad this document well past the short source.";

const T_INGEST: i64 = 1_000_000;
const T_EXPUNGE: i64 = 2_000_000;
const T_REINGEST: i64 = 3_000_000;

// ── Composer ────────────────────────────────────────────────────────────────

/// A per-test scratch directory, removed when the test ends, pass or fail.
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("corpuskit-phase-b-{tag}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create scratch directory");
        ScratchDir(dir)
    }

    fn database(&self) -> PathBuf {
        self.0.join("estate.sqlite3")
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A new SQLite storage instance over the estate file in `scratch`.
fn open_estate(scratch: &ScratchDir) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.database().to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    Arc::new(SqliteStorage::new(config).expect("open sqlite estate"))
}

/// One device: a standalone Corpus on its own SQLite estate. The scratch directory is declared
/// last, so it is removed after the corpus and storage are dropped.
struct Device {
    corpus: Corpus,
    storage: Arc<dyn Storage>,
    _scratch: ScratchDir,
}

impl Device {
    /// A device with the deterministic model: lexical and vector lanes, no float lane.
    fn open(tag: &str) -> Self {
        Self::with_model(tag, EmbeddingModelConfig::Deterministic)
    }

    fn with_model(tag: &str, model: EmbeddingModelConfig) -> Self {
        let scratch = ScratchDir::new(tag);
        let storage = open_estate(&scratch);
        let corpus = Corpus::open(Arc::clone(&storage), model).expect("open corpus");
        Device { corpus, storage, _scratch: scratch }
    }

    /// Deliver one row through the inbound seam with `upsert_sync` on `id`.
    fn deliver(&self, table: &str, values: Row) -> Result<(), String> {
        let seam = CorpusInboundSyncStorage::new(Arc::clone(&self.storage));
        seam.row_store()
            .upsert_sync(table, values, &["id".to_string()])
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// Deliver every erasure row of `rows` through the seam.
    fn deliver_erasures(&self, rows: Vec<Row>) {
        for row in rows {
            self.deliver("corpus_erasures", row).expect("deliver the erasure through the seam");
        }
    }

    /// Every chunk row of `source_id`.
    fn chunk_rows(&self, source_id: &str) -> Vec<Row> {
        let predicate = StoragePredicate::Eq(Column::new("chunks", "source_id"), TypedValue::Text(source_id.into()));
        self.storage
            .row_store()
            .query("chunks", Some(&predicate), &[], None, None)
            .expect("read chunk rows")
            .into_iter()
            .map(|row| row.values)
            .collect()
    }

    /// The chunk rows of `source_id` that still hold text (a scrubbed row holds "").
    fn texted_rows(&self, source_id: &str) -> Vec<Row> {
        self.chunk_rows(source_id).into_iter().filter(|row| !row_text(row).is_empty()).collect()
    }

    fn chunk_ids(&self, source_id: &str) -> Vec<Uuid> {
        self.chunk_rows(source_id).iter().map(row_id).collect()
    }

    /// Every `corpus_erasures` row of `source_id`, as the engine would ship it.
    fn erasure_rows(&self, source_id: &str) -> Vec<Row> {
        let predicate =
            StoragePredicate::Eq(Column::new("corpus_erasures", "source_id"), TypedValue::Text(source_id.into()));
        self.storage
            .row_store()
            .query("corpus_erasures", Some(&predicate), &[], None, None)
            .expect("read corpus_erasures")
            .into_iter()
            .map(|row| row.values)
            .collect()
    }

    /// The folded erasure stamp of `source_id` through the public store read.
    fn erasure_stamp(&self, source_id: &str) -> Option<HLC> {
        CorpusErasureStore::new(Arc::clone(&self.storage))
            .erasure_stamp(source_id)
            .expect("read the erasure stamp")
    }
}

// ── Row and identity helpers ────────────────────────────────────────────────

fn row_id(row: &Row) -> Uuid {
    match row.get("id") {
        Some(TypedValue::Uuid(id)) => *id,
        Some(TypedValue::Text(text)) => Uuid::parse_str(text).expect("id parses as a UUID"),
        other => panic!("id is not a UUID: {other:?}"),
    }
}

fn row_text(row: &Row) -> String {
    match row.get("text") {
        Some(TypedValue::Text(text)) => text.clone(),
        other => panic!("text is not Text: {other:?}"),
    }
}

/// The erasure rows of `source_id` produced by a fresh device that expunges it at `at`. The
/// rows stand in for a peer's erasure, as they would arrive over sync.
fn expunged_elsewhere(tag: &str, source_id: &str, at: i64) -> Vec<Row> {
    let elsewhere = Device::open(tag);
    elsewhere.corpus.expunge(source_id, at).expect("expunge on the other device");
    elsewhere.erasure_rows(source_id)
}

/// The chunk id S-249 derives for `text` ingested into `source_id` (offset 0) while the source's
/// folded frontier is `frontier`: UUIDv5 over the chunk namespace, with the name
/// `source US 0 US text US erasure:physical.logical.node`.
fn frontier_chunk_id(source_id: &str, text: &str, frontier: HLC) -> Uuid {
    let frontier_field = format!("erasure:{}.{}.{}", frontier.physical_time, frontier.logical_count, frontier.node_id);
    let name = [source_id, "0", text, frontier_field.as_str()].join("\u{1f}");
    let namespace = Uuid::parse_str(CHUNK_NAMESPACE).expect("chunk namespace");
    Uuid::new_v5(&namespace, name.as_bytes())
}

// ── S-256 helpers ─────────────────────────────────────────────────────────────

/// A Federation engine enabled on `device`'s storage, which creates the Federation side schema.
fn enabled_engine(device: &Device, relay: &Arc<dyn Relay>) -> FederationSyncEngine {
    let mut engine = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::clone(relay));
    CorpusKitSync::enable(&mut engine, corpus_kit::CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE), Arc::clone(&device.storage)).expect("enable the federation engine");
    engine
}

/// How many of `keys` the fence would newly fence in `table`: a key already fenced counts zero.
fn newly_fenced(device: &Device, table: &str, keys: &[Uuid]) -> usize {
    let mut fenced = 0;
    device
        .storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            fenced = fed_outbound_fence_entries(txn, table, keys)?;
            Ok(())
        })
        .expect("read the fence in a transaction");
    fenced
}

// ── S-249: identity of an identical re-add after erasure ─────────────────────

/// S-249 item 2: an identical text re-added after an erasure takes the frontier-named id. The
/// old row stays scrubbed, so exactly one live row holds the text and it has the new id.
#[test]
fn s249_re_add_after_local_expunge_takes_a_new_identity() {
    let _guard = shared_lock();
    let a = Device::open("s249-identity");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_INGEST).expect("A ingests X");
    a.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("A expunges S");
    let frontier = a.erasure_stamp(SOURCE_S).expect("S is erased");
    a.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST).expect("A re-ingests X");

    let live = a.texted_rows(SOURCE_S);
    assert_eq!(live.len(), 1, "one live row holds the re-added text");
    assert_eq!(
        row_id(&live[0]),
        frontier_chunk_id(SOURCE_S, TEXT_X, frontier),
        "the re-added chunk is named by the frontier (S-249 item 2)"
    );
}

/// S-249 item 4: a device that received the erasure and then ingests the identical text takes
/// the frontier-named identity, not the three-field name.
#[test]
fn s249_re_add_after_receiving_the_erasure_takes_a_new_identity() {
    let _guard = shared_lock();
    let b = Device::open("s249-received");
    b.deliver_erasures(expunged_elsewhere("s249-received-erasure", SOURCE_S, T_EXPUNGE));
    let frontier = b.erasure_stamp(SOURCE_S).expect("B holds the received erasure");
    b.corpus.ingest(TEXT_X, SOURCE_S, T_REINGEST).expect("B ingests the identical text");

    let live = b.texted_rows(SOURCE_S);
    assert_eq!(live.len(), 1, "B writes one live row for the identical text");
    assert_eq!(row_id(&live[0]), frontier_chunk_id(SOURCE_S, TEXT_X, frontier), "B's re-add is frontier-named");
}

// ── S-256: the expunge fence past the bind limit ────────────────────────────

/// S256 bind limit: a source of 450 distinct covered keys is fenced in full by one expunge, and
/// the unaffected source and a later re-add are not fenced. The expunge retires covered keys in
/// batches of 449 (`retire_chunk_keys_in` in `rust/src/sync_engine_state_store/retire_chunk_keys_in.rs`: each key
/// binds two spellings plus the table name, so 449 keys stay within 900 bound values), so 450
/// keys are the least that need a second batch. The covered rows are filed in one transaction
/// through `BundleStore::insert_into`, as an ingest window files them, each with the identity an
/// ingest of its text would give it, stamped below `T_INGEST` in key order. Bind values are not
/// measured here; the test checks coverage only.
#[test]
fn s256_fence_covers_every_chunk_key_past_the_bind_limit() {
    let _guard = shared_lock();
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let device = Device::open("s256-bind");
    let _engine = enabled_engine(&device, &relay);
    let seeded: Vec<Chunk> = (0..450)
        .map(|n| {
            let text = format!("bind chunk {n} zebrafish note {n}.");
            let stamp = HLC::new(T_INGEST - 1_000 + n as i64, 0, 1);
            Chunk::content_addressed(SOURCE_S, 0, text.len(), text, stamp, BTreeMap::new())
        })
        .collect();
    let bundles = BundleStore::open(Arc::clone(&device.storage)).expect("open the bundle store");
    device
        .storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            bundles
                .insert_into(&seeded, T_INGEST, &txn.row_store())
                .map(|_| ())
                .map_err(|error| StorageError::BackendError { underlying: error.to_string() })
        })
        .expect("file 450 chunks");
    device.corpus.ingest(TEXT_T_PADDED, SOURCE_T, T_INGEST).expect("ingest the unaffected source");
    let covered = device.chunk_ids(SOURCE_S);
    assert_eq!(covered.len(), 450, "450 distinct covered keys");
    let unaffected = device.chunk_ids(SOURCE_T);

    device.corpus.expunge(SOURCE_S, T_EXPUNGE).expect("expunge S past the bind limit");
    assert_eq!(newly_fenced(&device, "chunks", &covered), 0, "every covered key is already fenced (S-256 item 1)");
    assert_eq!(
        newly_fenced(&device, "chunks", &unaffected),
        unaffected.len(),
        "the unaffected source's keys are not fenced"
    );

    device.corpus.ingest("bind chunk 0 zebrafish note 0.", SOURCE_S, T_REINGEST).expect("re-add chunk 0");
    let readd: Vec<Uuid> = device.texted_rows(SOURCE_S).iter().map(row_id).collect();
    assert_eq!(readd.len(), 1, "one live re-add holds the text");
    assert_eq!(newly_fenced(&device, "chunks", &readd), 1, "a re-add takes a new key that is not fenced");
}

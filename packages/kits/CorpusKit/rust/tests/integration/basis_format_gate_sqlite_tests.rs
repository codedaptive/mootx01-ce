//! The open-path format-version gate over a real SQLite estate: an estate
//! whose persisted basis and counts rows were written by another codec
//! generation (same provider magic, another format-version byte) must
//!
//!   1. open without error — the estate stays usable;
//!   2. serve the affected slot UNTRAINED (the float lane reports the
//!      structural opt-out, never vectors pooled one way against queries pooled
//!      another);
//!   3. refuse to restore the stale counts (`restore_counts_into` returns
//!      `Ok(false)`, the same contract as the invalidation sentinel);
//!   4. republish current-format basis and counts rows on the next retrain,
//!      after which the float lane serves again.
//!
//! The stale rows are produced by rewriting a freshly trained estate's rows
//! with the version byte changed — the shape an estate from an earlier codec presents to
//! this build. The framing rule the gate uses (`basis_blob_frame::is_stale_version`)
//! is tested in the unit program's basis_format_gate_tests.rs.

use corpus_kit::basis_blob_frame;
use corpus_kit::corpus_provider_counts_store::{CorpusProviderCountsStore, PersistedCounts};
use corpus_kit::{BasisStore, Corpus, EmbeddingModelConfig, PersistedBasis};
use corpus_kit_providers::{RandomIndexingProvider, BASIS_FORMAT_VERSION};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use std::sync::Arc;
use uuid::Uuid;

use crate::scratch;
use scratch::ScratchDir;

use crate::serial::shared_lock;

const DOCS: [&str; 5] = [
    "car engine drive road vehicle",
    "vehicle road transport car fuel",
    "engine fuel combustion power car",
    "dog bark run fetch animal",
    "animal run cat dog pet",
];
const NOW_MILLIS: i64 = 1_700_000_000_000;
const MODEL_ID: &str = "random-indexing-v1";
const MODEL_VERSION: &str = "1.1.0";

/// A unique on-disk SQLite path inside a scratch directory. The directory,
/// with the file and its `-wal` / `-shm` siblings, goes when the guard drops.
fn scratch_path() -> (String, ScratchDir) {
    let scratch = ScratchDir::new("format-gate");
    (scratch.file("estate.sqlite3"), scratch)
}

/// Real SQLite, so the persist → reopen path reads the rows back the way an
/// estate on disk presents them.
fn storage_at(path: &str) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    Arc::new(SqliteStorage::new(config).expect("open sqlite"))
}

/// A fresh instance over the file with the basis and counts declarations
/// registered on it through `open_existing` (an instance reads only the tables
/// declared on it, and `Corpus::open` migrated both schemas on its own
/// instance). No DDL and no ledger write.
fn declared_store_storage_at(path: &str) -> Arc<dyn Storage> {
    let storage = storage_at(path);
    storage
        .open_existing(&BasisStore::schema_declaration())
        .expect("open_existing basis declaration");
    storage
        .open_existing(&CorpusProviderCountsStore::schema_declaration())
        .expect("open_existing counts declaration");
    storage
}

fn ri_corpus(storage: Arc<dyn Storage>) -> Corpus {
    Corpus::open(
        storage,
        EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) },
    )
    .expect("Corpus::open")
}

#[test]
fn stale_format_opens_untrained_and_reindex_republishes() {
    let _g = shared_lock();
    let (path, _scratch) = scratch_path();

    // 1. Train and persist a current-format basis + counts.
    {
        let corpus = ri_corpus(storage_at(&path));
        for (i, doc) in DOCS.iter().enumerate() {
            corpus.ingest(doc, &format!("doc-{i}"), NOW_MILLIS).expect("ingest");
        }
        corpus.reindex(NOW_MILLIS).expect("reindex");
        // A trained basis embeds the probe; an untrained slot returns [].
        let trained = corpus.embed_float("car engine").expect("embed_float");
        assert!(!trained.is_empty(), "a trained corpus must embed through its basis");
    }

    // 2. Rewrite both rows under an earlier format version: the shape an
    //    estate written by the earlier codec presents.
    let stale_version = BASIS_FORMAT_VERSION.wrapping_sub(1);
    {
        let storage = declared_store_storage_at(&path);
        let basis_store = BasisStore::new(Arc::clone(&storage));
        let persisted = basis_store
            .load(MODEL_ID, MODEL_VERSION)
            .expect("load")
            .expect("basis row");
        let mut basis = persisted.basis.clone();
        basis[4] = stale_version;
        basis_store
            .upsert(&PersistedBasis {
                model_id: MODEL_ID.to_string(),
                model_version: MODEL_VERSION.to_string(),
                basis,
                trained_at_secs: persisted.trained_at_secs,
                trained_chunk_count: persisted.trained_chunk_count,
            })
            .expect("upsert stale basis");

        let counts_store = CorpusProviderCountsStore::new(Arc::clone(&storage));
        let counts = counts_store
            .load(MODEL_ID, MODEL_VERSION)
            .expect("load counts")
            .expect("counts row");
        let mut stale_counts = counts.counts.clone();
        stale_counts[4] = stale_version;
        counts_store
            .upsert(&PersistedCounts {
                model_id: MODEL_ID.to_string(),
                model_version: MODEL_VERSION.to_string(),
                counts: stale_counts,
                document_count: counts.document_count,
                vocab_size: counts.vocab_size,
                updated_at_millis: counts.updated_at_millis,
            })
            .expect("upsert stale counts");

        // 3. The counts gate on its own: a fresh provider refuses the stale
        //    row with Ok(false) (the sentinel contract), not an error.
        let mut fresh = RandomIndexingProvider::new();
        let restored = counts_store
            .restore_counts_into(&mut fresh, MODEL_ID, MODEL_VERSION)
            .expect("restore must not error on a stale frame");
        assert!(!restored, "a stale-format counts row restores as 'no counts'");
    }

    // Reopen over the same file: the slot must open untrained.
    let reopened = ri_corpus(storage_at(&path));
    let untrained = reopened.embed_float("car engine").unwrap_or_default();
    assert!(
        untrained.is_empty(),
        "a stale-format basis must open the slot untrained (empty embedding); got {} dims",
        untrained.len()
    );

    // 4. The retrain republishes current-format rows and the lane serves.
    reopened.reindex(NOW_MILLIS).expect("reindex after stale open");
    let storage = declared_store_storage_at(&path);
    let republished = BasisStore::new(Arc::clone(&storage))
        .load(MODEL_ID, MODEL_VERSION)
        .expect("load")
        .expect("basis row");
    assert_eq!(
        basis_blob_frame::format_version(&republished.basis),
        Some(BASIS_FORMAT_VERSION),
        "reindex must republish the basis in the current format"
    );
    let counts_after = CorpusProviderCountsStore::new(storage)
        .load(MODEL_ID, MODEL_VERSION)
        .expect("load counts")
        .expect("counts row");
    assert_eq!(
        basis_blob_frame::format_version(&counts_after.counts),
        Some(BASIS_FORMAT_VERSION),
        "reindex must republish the counts in the current format"
    );
    let retrained = reopened.embed_float("car engine").expect("embed_float");
    assert!(!retrained.is_empty(), "after the retrain the basis must embed again");
}

// Estate, trainable spy models and erasure fixtures. The integration program includes this file
// by path as well, so it carries its own imports instead of `use super::*`.
// Past 150 lines: the fixtures this folder's tests and the integration program both include; one file keeps the shared set in one place.
use corpus_kit::{Corpus, CorpusInboundSyncStorage, CorpusKitError, EmbeddingModelConfig, TrainableEmbeddingBasis};
use engram_lib::Engram;
use persistence_kit::{BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage, StoragePredicate, TypedValue};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use synapsekit::{EmbeddingProvider, SynapseKitError};
use uuid::Uuid;

pub(crate) const SOURCE_S: &str = "source-S";

pub(crate) const TEXT_S: &str = "zebrafish archive notes kept for the record.";

pub(crate) const T_INGEST: i64 = 1_000_000;
pub(crate) const T_EXPUNGE: i64 = 2_000_000;

/// A per-test scratch directory, removed when the estate is dropped.
pub(crate) struct ScratchDir(pub(crate) PathBuf);

impl ScratchDir {
    pub(crate) fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("corpuskit-sync-state-{tag}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create scratch directory");
        ScratchDir(dir)
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// One SQLite estate. `storage` is declared before `scratch`, so the storage closes before the
/// directory is removed.
pub(crate) struct Estate {
    pub(crate) storage: Arc<dyn Storage>,
    pub(crate) scratch: ScratchDir,
}

impl Estate {
    pub(crate) fn open(tag: &str) -> Self {
        let scratch = ScratchDir::new(tag);
        let storage = open_storage(&scratch);
        Estate { storage, scratch }
    }

    /// Close the storage and open it again over the same file.
    pub(crate) fn reopen(self) -> Self {
        let Estate { storage, scratch } = self;
        drop(storage);
        let storage = open_storage(&scratch);
        Estate { storage, scratch }
    }

    pub(crate) fn corpus(&self) -> Corpus {
        Corpus::open(Arc::clone(&self.storage), EmbeddingModelConfig::Deterministic).expect("open corpus")
    }
}

pub(crate) fn open_storage(scratch: &ScratchDir) -> Arc<dyn Storage> {
    let database = scratch.0.join("estate.sqlite3");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: database.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 },
    );
    Arc::new(SqliteStorage::new(config).expect("open sqlite estate"))
}

/// The chunk ids of `source_id` on `storage`.
pub(crate) fn chunk_ids(storage: &Arc<dyn Storage>, source_id: &str) -> Vec<Uuid> {
    let predicate = StoragePredicate::Eq(Column::new("chunks", "source_id"), TypedValue::Text(source_id.into()));
    storage
        .row_store()
        .query("chunks", Some(&predicate), &[], None, None)
        .expect("read chunk rows")
        .into_iter()
        .filter_map(|row| match row.values.get("id") {
            Some(TypedValue::Uuid(id)) => Some(*id),
            _ => None,
        })
        .collect()
}

// ── Reopen and S251 cleanup and training: two held models, trainable spies ───

pub(crate) const MODEL_RI: &str = "spy-ri-v1";
pub(crate) const MODEL_LSA: &str = "spy-lsa-v1";

/// Separates the texts in a spy's basis and counts blobs. No test text contains it.
pub(crate) const BLOB_SEPARATOR: char = '\u{1e}';

/// The (model id, text) pairs every spy has trained, folded or embedded, in call order.
pub(crate) type Trace = Arc<Mutex<Vec<(String, String)>>>;

/// A trainable test provider. Every text it trains, folds or embeds is appended to `trace` as
/// (model id, text), and all of its fresh reconstructions share that trace. It needs no model
/// weights: it embeds to a fixed-width vector, and its basis is its trained texts, so a reopen
/// reconstructs it exactly.
pub(crate) struct TraceSpy {
    pub(crate) model: &'static str,
    pub(crate) trace: Trace,
    pub(crate) trained: Vec<String>,
    pub(crate) counts: Vec<String>,
}

impl TraceSpy {
    pub(crate) fn new(model: &'static str, trace: &Trace) -> Self {
        TraceSpy { model, trace: Arc::clone(trace), trained: Vec::new(), counts: Vec::new() }
    }

    pub(crate) fn record(&self, texts: &[&str]) {
        let mut trace = self.trace.lock().expect("trace lock");
        trace.extend(texts.iter().map(|text| (self.model.to_string(), text.to_string())));
    }

    pub(crate) fn rebuilt(&self, basis: &[u8]) -> Result<TraceSpy, CorpusKitError> {
        Ok(TraceSpy {
            model: self.model,
            trace: Arc::clone(&self.trace),
            trained: decode_blob(basis)?,
            counts: Vec::new(),
        })
    }
}

impl EmbeddingProvider for TraceSpy {
    fn model_id(&self) -> &str {
        self.model
    }

    fn model_version(&self) -> &str {
        "1.0.0"
    }

    fn embed(&self, text: &str) -> Result<Engram, SynapseKitError> {
        self.record(&[text]);
        Ok(Engram::ZERO)
    }

    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        self.record(&[text]);
        Ok(vec![1.0, 1.0 + text.len() as f32])
    }
}

impl TrainableEmbeddingBasis for TraceSpy {
    fn train_on_corpus(&mut self, texts: &[&str]) {
        self.trained.clear();
        self.accumulate_training(texts);
    }

    fn accumulate_training(&mut self, texts: &[&str]) {
        self.record(texts);
        self.trained.extend(texts.iter().map(|text| text.to_string()));
    }

    fn finalize_training(&mut self) {}

    fn serialize_basis(&self) -> Vec<u8> {
        encode_blob(&self.trained)
    }

    fn reconstruct_basis(&self, basis: &[u8]) -> Result<Box<dyn EmbeddingProvider>, CorpusKitError> {
        let spy: Box<dyn EmbeddingProvider> = Box::new(self.rebuilt(basis)?);
        Ok(spy)
    }

    fn release_basis(&mut self) {
        self.trained.clear();
    }

    fn reconstruct_trainable_basis(&self, basis: &[u8]) -> Result<Box<dyn TrainableEmbeddingBasis>, CorpusKitError> {
        let spy: Box<dyn TrainableEmbeddingBasis> = Box::new(self.rebuilt(basis)?);
        Ok(spy)
    }

    fn add_to_counts(&mut self, text: &str) {
        self.record(&[text]);
        self.counts.push(text.to_string());
    }

    fn serialize_counts(&self) -> Vec<u8> {
        encode_blob(&self.counts)
    }

    fn restore_counts(&mut self, bytes: &[u8]) -> Result<(), CorpusKitError> {
        self.counts = decode_blob(bytes)?;
        Ok(())
    }

    fn counts_vocabulary_size(&self) -> usize {
        self.counts.len()
    }
}

pub(crate) fn encode_blob(texts: &[String]) -> Vec<u8> {
    texts.join(&BLOB_SEPARATOR.to_string()).into_bytes()
}

pub(crate) fn decode_blob(blob: &[u8]) -> Result<Vec<String>, CorpusKitError> {
    let text = std::str::from_utf8(blob).map_err(|error| CorpusKitError::DecodingFailure(error.to_string()))?;
    if text.is_empty() {
        return Ok(Vec::new());
    }
    Ok(text.split(BLOB_SEPARATOR).map(str::to_string).collect())
}

/// The two held model slots, both trainable spies sharing `trace`.
pub(crate) fn open_two_held_models(storage: &Arc<dyn Storage>, trace: &Trace) -> Corpus {
    let models = vec![
        EmbeddingModelConfig::RandomIndexing { provider: Box::new(TraceSpy::new(MODEL_RI, trace)) },
        EmbeddingModelConfig::Lsa { provider: Box::new(TraceSpy::new(MODEL_LSA, trace)) },
    ];
    Corpus::open_many(Arc::clone(storage), models).expect("open two held models")
}

/// Hold the erasure of `source_id` on `receiver`: another estate expunges it, and its erasure row
/// reaches the receiver through the inbound seam, which scrubs the receiver's covered chunks. This
/// is a direct fixture for the cleanup and training gates, not transport proof.
pub(crate) fn hold_erasure_of(receiver: &Arc<dyn Storage>, source_id: &str, tag: &str, at: i64) {
    let elsewhere = Estate::open(tag);
    elsewhere.corpus().expunge(source_id, at).expect("expunge elsewhere");
    let seam = CorpusInboundSyncStorage::new(Arc::clone(receiver));
    let predicate = StoragePredicate::Eq(Column::new("corpus_erasures", "source_id"), TypedValue::Text(source_id.into()));
    for row in elsewhere
        .storage
        .row_store()
        .query("corpus_erasures", Some(&predicate), &[], None, None)
        .expect("read the erasure rows")
    {
        seam.row_store()
            .upsert_sync("corpus_erasures", row.values, &["id".to_string()])
            .expect("deliver the erasure through the seam");
    }
}

/// The number of `ids` that have a row for `model` in the `vectors` table, read raw: every
/// generation and every payload kind, binary or float, with nothing decoded.
pub(crate) fn held_row_count_every_generation(storage: &Arc<dyn Storage>, ids: &[Uuid], model: &str) -> usize {
    let rows = storage.row_store();
    ids.iter()
        .filter(|id| {
            let predicate = StoragePredicate::And(vec![
                StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text(id.to_string())),
                StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(model.into())),
            ]);
            !rows.query("vectors", Some(&predicate), &[], None, None).expect("read vectors").is_empty()
        })
        .count()
}

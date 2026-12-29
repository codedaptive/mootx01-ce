// Corpus basis persistence tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup corpus_basis_persistence_tests's child test modules share; one file keeps the helpers they share.
//! Cross-port conformance for the basis-persistence +
//! training lifecycle (single provider).
//!
//! The load-bearing test is the
//! persist → reopen → embed proof: ingest a FIXED corpus with a trainable RI
//! provider, `reindex` (train + persist a fresh basis), close, reopen over the
//! SAME on-disk SQLite file (load-on-open reconstructs the trained provider),
//! and embed a FIXED query. The persisted basis blob must equal the α canonical
//! blob BYTE-FOR-BYTE and the reopened embedding must equal the α canonical
//! "car engine" bit patterns — the SAME shared fixture the Swift leg is
//! canonical for. This proves persist → reopen → embed is cross-port
//! deterministic.
//!
//! Real SQLite (file-backed), never InMemory: the persist→reopen path must
//! exercise genuine primitive-form read-back (a TIMESTAMP column round-trips as
//! a parsed `Timestamp(i64)` here), the same discipline as bundle_store_tests.

// Tests basis persistence for RI and LSA providers.

use corpus_kit::{
    BasisStore, Corpus, CorpusPathReason, EmbeddingModelConfig, PersistedBasis,
    TrainableEmbeddingBasis, TrainingPathDecision,
};
use corpus_kit::FloatLaneOutcome;
use corpus_kit_providers::RandomIndexingProvider;
use corpus_kit_providers::LsaProvider;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::scratch;
use scratch::ScratchDir;

use crate::serial::shared_lock;

/// The five α RI docs as raw single-chunk texts. `default_keyword_tokens`
/// tokenizes each back to the α token arrays, so training on these reproduces
/// the α basis exactly. A short single-sentence doc yields one chunk whose text
/// equals the doc, so the chunk texts trained on equal the α corpus.
const RI_DOCS: [&str; 5] = [
    "car engine drive road vehicle",
    "vehicle road transport car fuel",
    "engine fuel combustion power car",
    "dog bark run fetch animal",
    "animal run cat dog pet",
];

const NOW_MILLIS: i64 = 1_700_000_000_000;

/// A unique on-disk SQLite path inside a scratch directory. The directory,
/// with the file and its `-wal` / `-shm` siblings, goes when the guard drops.
fn scratch_path() -> (String, ScratchDir) {
    let scratch = ScratchDir::new("basis");
    (scratch.file("estate.sqlite3"), scratch)
}

/// Open a SqliteStorage over `path`. A SECOND open over the same path reopens
/// the persisted file — the load-on-open path.
fn storage_at(path: &str) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    );
    Arc::new(SqliteStorage::new(config).expect("open sqlite"))
}

/// A fresh instance over `path` with BasisStore's declaration registered on it
/// through `open_existing`. An instance reads only the tables declared on it;
/// the corpus migrated the schema on its own instance (no DDL, no ledger write).
fn basis_storage_at(path: &str) -> Arc<dyn Storage> {
    let storage = storage_at(path);
    storage
        .open_existing(&BasisStore::schema_declaration())
        .expect("open_existing basis declaration");
    storage
}

fn fresh_ri_corpus(storage: Arc<dyn Storage>) -> Corpus {
    Corpus::open(
        storage,
        EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::new()),
        },
    )
    .expect("Corpus::open must succeed")
}

// ── §7 maintained counts wiring ──

use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;

fn lsa_car_doc(n: usize) -> String {
    format!("car engine fuel road vehicle drive speed combustion power auto document {n}")
}

fn lsa_animal_doc(n: usize) -> String {
    format!("dog cat bark fetch run animal pet fur forest wild document {n}")
}

fn fresh_lsa_corpus(storage: Arc<dyn Storage>) -> Corpus {
    Corpus::open(
        storage,
        EmbeddingModelConfig::Lsa {
            provider: Box::new(LsaProvider::default_new()),
        },
    )
    .expect("Corpus::open with LSA must succeed")
}

/// Read the physical SQLite value, not the timestamp decoder, so a unit error
/// cannot hide behind a matching conversion on read. Every chunk must have both
/// the binary lane (0) and the float lane (1) under the configured RI model.
fn assert_vector_filed_at(path: &str, source_id: &str, expected: &str) {
    let connection = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("sqlite initialisation refused")
        .expect("open read-only");
    // PersistenceKit stores UUID columns uppercase; vector item IDs are the
    // lowercase UUID strings emitted by the legacy Corpus writers.
    let mut statement = connection.prepare(
        "SELECT item_id, vector_index, model_id, kind, filed_at, typeof(filed_at) \
         FROM vectors WHERE item_id IN (SELECT lower(id) FROM chunks WHERE source_id = ?1)",
    ).expect("prepare vector read-back");
    let rows: Vec<(String, i64, String, i64, String, String)> = statement
        .query_map([source_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?))
        })
        .expect("query vector rows")
        .collect::<Result<_, _>>()
        .expect("decode vector rows");
    assert!(!rows.is_empty(), "source {source_id} must write vectors");
    let mut lanes = std::collections::BTreeMap::<String, std::collections::BTreeSet<(i64, i64)>>::new();
    for (item_id, vector_index, model_id, kind, filed_at, storage_type) in rows {
        assert_eq!(model_id, "random-indexing-v1");
        assert_eq!(storage_type, "text", "filed_at must be stored as TEXT");
        lanes.entry(item_id.clone()).or_default().insert((vector_index, kind));
        assert_eq!(filed_at, expected, "caller instant for source {source_id}, item {item_id}, lane {vector_index}, kind {kind}");
    }
    for (item_id, actual) in lanes {
        assert_eq!(actual, std::collections::BTreeSet::from([(0, 0), (1, 1)]),
            "both binary and float representations for {item_id}");
    }
}

const DIGEST_CORPUS: [&str; 8] = [
    "car engine drive road vehicle",
    "vehicle road transport car fuel",
    "engine fuel combustion power car",
    "dog bark run fetch animal",
    "animal run cat dog pet",
    "river stream water flow fish",
    "fish swim river current water",
    "mountain peak climb trail path",
];

/// Opens the RandomIndexing `1.0.0` provider envelope that the shared alpha
/// fixture was built with. Production defaults are 1.1, which invalidates bases
/// trained under the pre-correction tokenizer contract; this helper keeps the
/// 1.0.0 envelope so those bases can still be exercised.
fn legacy_ri_corpus(storage: Arc<dyn Storage>) -> Corpus {
    Corpus::open(
        storage,
        EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::with_parameters(
                "random-indexing-v1",
                "1.0.0",
                corpus_kit_providers::RI_PROJECTION_SEED,
            )),
        },
    )
    .expect("Corpus::open legacy fixture provider must succeed")
}

/// The α RI canonical fixture: trained-basis blob + per-probe embedding bits.
/// Embedded with `include_bytes!` (hermetic). Swift is the canonical source;
/// this Rust leg asserts byte/bit-identity against the SAME shared fixture.
const RI_FIXTURE: &[u8] = include_bytes!("../../../Tests/SharedVectors/ri_basis_blob.json");

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RiBasisFixture {
    blob_base64: String,
    embeddings: Vec<FixtureEmbedding>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FixtureEmbedding {
    text: String,
    float_bits: Vec<u32>,
}

/// Inline base64 decoder (C-1: no external crate). Mirrors the providers'
/// `basis_fixture::decode_base64` shape; standard alphabet, '=' padding.
fn decode_base64(s: &str) -> Vec<u8> {
    fn val(c: u8) -> i32 {
        match c {
            b'A'..=b'Z' => (c - b'A') as i32,
            b'a'..=b'z' => (c - b'a' + 26) as i32,
            b'0'..=b'9' => (c - b'0' + 52) as i32,
            b'+' => 62,
            b'/' => 63,
            _ => -1,
        }
    }
    let mut out = Vec::new();
    let mut buf = 0i32;
    let mut bits = 0;
    for &c in s.as_bytes() {
        if c == b'=' {
            break;
        }
        let v = val(c);
        if v < 0 {
            continue;
        }
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    out
}

/// A fresh instance over `path` with the counts store's declaration registered
/// on it through `open_existing`, as `basis_storage_at` does for the basis.
fn counts_storage_at(path: &str) -> Arc<dyn Storage> {
    let storage = storage_at(path);
    storage
        .open_existing(&CorpusProviderCountsStore::schema_declaration())
        .expect("open_existing counts declaration");
    storage
}

const RI_MODEL_ID: &str = "random-indexing-v1";

const RI_MODEL_VERSION: &str = "1.1.0";

mod filed_at;
mod reindex_and_first_ingest;
mod degenerate_basis;
mod lifecycle_and_cross_port;
mod maintained_counts;
mod ingest_queue;
mod finalize_from_counts;

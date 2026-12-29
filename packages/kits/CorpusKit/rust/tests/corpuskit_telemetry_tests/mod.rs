// CorpusKit telemetry tests, one subject per child module (declared at the end of this file).
//! CorpusKit telemetry integration tests.
//!
//! Section numbers group the tests:
//!
//!   §1 Disabled gate: no metric emitted when monitoring is OFF.
//!   §2 Enabled gate: metrics emitted when monitoring is ON.
//!   §3 Metric shapes: names, tags, and values match the corpuskit.* spec.
//!   §4 Conformance: result count, chunk ids, chunk text, and fused score match with monitoring on and off.
//!
//! Notes on global state isolation:
//!   BundleStore::insert and recall() call Intellectus via the report! macro,
//!   which uses the process-wide Intellectus singleton (enabled flag + installed
//!   sink). The test files share one process (tests/main.rs) and run in parallel.
//!
//!   The one lock in tests/serial has two modes. Every test here installs a
//!   capturing sink or turns monitoring on, so each holds the exclusive mode
//!   through `telemetry_lock()` for its whole run. Tests elsewhere that only
//!   call an emitter hold the shared mode, so none of them runs while a test
//!   here counts samples, and the exact-count assertions see only this test's
//!   emissions.
//!
//!   Dropping the `telemetry_lock()` guard turns monitoring off and installs
//!   the no-op sink before it releases the lock, on pass and on panic, so the
//!   next holder starts from the defaults. A panicking holder does not poison
//!   the lock for the tests after it.

use std::sync::{Arc, Mutex};

use corpus_kit::{
    recall, default_keyword_tokens, BundleStore, Chunk, HybridRecallConfiguration, InvertedIndexStore,
};
use engram_lib::Engram;
use intellectus_lib::{Intellectus, StatSample, StatsSink};
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;
use uuid::Uuid;
use synapsekit::VectorStore;

use crate::serial::telemetry_lock;

// ---- Helper: capturing sink ----

/// Records every received StatSample. Thread-safe via Mutex.
struct CapturingSink {
    samples: Mutex<Vec<StatSample>>,
}

impl CapturingSink {
    fn new() -> Self {
        CapturingSink {
            samples: Mutex::new(Vec::new()),
        }
    }

    /// Count samples whose name starts with `prefix`.
    fn count_prefix(&self, prefix: &str) -> usize {
        self.samples
            .lock()
            .unwrap()
            .iter()
            .filter(|s| {
                if let StatSample::Metric { name, .. } = s {
                    name.starts_with(prefix)
                } else {
                    false
                }
            })
            .count()
    }

    fn all_samples(&self) -> Vec<StatSample> {
        self.samples.lock().unwrap().clone()
    }
}

impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) {
        self.samples.lock().unwrap().push(sample);
    }
}

// ---- Helpers: fresh stores ----

fn make_fresh_bundle_store() -> BundleStore {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    BundleStore::open(storage).expect("open bundle store")
}

fn make_fresh_vector_store() -> Arc<VectorStore> {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    VectorStore::open_shared(storage).expect("open vector store")
}

/// Build three deterministic chunks and return them along with the ids.
/// Uses Chunk::derive_id for content-addressed, deterministic UUIDs so
/// the same chunk_id is produced across calls with the same arguments.
fn make_three_chunks() -> Vec<Chunk> {
    let texts = ["alpha document", "beta document", "gamma document"];
    texts
        .iter()
        .enumerate()
        .map(|(i, text)| {
            let id = Chunk::derive_id("src-tel", i * 10, text);
            let hlc = HLC {
                physical_time: i as i64,
                logical_count: 0,
                node_id: 1,
            };
            Chunk::new(id, "src-tel", i * 10, text.len(), *text, hlc, BTreeMap::new())
        })
        .collect()
}

/// A fixed deterministic probe engram.
fn test_probe() -> Engram {
    Engram::new(0, 0, 0, 0)
}

mod gate;
mod metric_shapes;
mod conformance;

//! Tests for the import/migration-scale bulk ingest path.
//!
//! The acceptance contract:
//! import-scale ingestion must be bounded in both reachable modes —
//! sidecar-less bulk import avoids a per-row full-index rebuild, and
//! sidecar-backed import avoids a per-row whole-sidecar rewrite plus per-row
//! index rebuild. The batch `add_payloads` API (one sidecar write + one index
//! build per batch) and the write-behind single-add path (deferred sidecar flush,
//! persisted by `flush()`).

#[path = "../shared/bulk_ingest_fixtures.rs"]
mod bulk_ingest_fixtures;
mod revision_fixtures;
mod position_fixtures;
mod sidecar_write_bounds;
mod one_build_equivalence;
mod single_add_and_memory_window;
mod crash_recovery;
mod mih_and_mixed_batches;
mod back_pressure;
mod deferred_window_revisions;
mod filed_at_precision;
mod memory_only_revisions;
mod same_batch_revisions;
mod same_batch_same_version;
mod same_batch_distinct_and_rejection;

use bulk_ingest_fixtures::*;
use revision_fixtures::*;
use position_fixtures::*;

use engram_lib::Engram;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;
use persistence_kit::Storage;
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;
use synapsekit::engine::mih::MIHBandCount;
use synapsekit::engine::payload::VectorPayload;
use synapsekit::{
    engine::metric::FloatMetric, ResidentArrayStore, SynapseKitError, VectorPayloadInput,
    VectorStore,
};

/// Deterministic binary engram for index i. Spreads bits across all four
/// blocks so distances are non-trivial and the corpus is well separated.
fn engram(i: usize) -> Engram {
    let u = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    Engram::new(u, u ^ 0xFFFF_0000_FFFF_0000, (u << 1) | 1, !u)
}

fn binary_input(i: usize) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: format!("chunk-{i}"),
        vector_index: 0,
        payload: VectorPayload::from_engram(&engram(i)),
        model_id: "minilm".to_string(),
        model_version: "1.0.0".to_string(),
        filed_at_ms: FILED_AT,
    }
}

fn tmp_db(dir: &Path) -> PathBuf {
    dir.join(format!("vk_bulk_{}.db", Uuid::new_v4()))
}

fn tmp_vec(dir: &Path) -> PathBuf {
    dir.join(format!("vk_bulk_{}.vec", Uuid::new_v4()))
}

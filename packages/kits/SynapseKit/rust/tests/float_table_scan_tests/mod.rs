//! Float table scan (`find_nearest_float` / `find_farthest_float` on a
//! diskBacked store, or after an admission refusal): cost shape and result
//! parity.
//!
//! - Memory and allocation shape: the scan reads the table in pages and
//!   scores each row from its payload bytes, so its peak heap is a page, not
//!   the table, and the per-row allocation count is the storage layer's row
//!   bookkeeping only.
//! - Result parity: the scan returns the list the resident float index
//!   returns, for all three metrics, nearest and farthest, ties included
//!   (SPEC B-13), whatever the page size.
//!
//! The Swift twin is FloatTableScanTests.swift; test names correspond
//! (R-14).

mod parity_corpus;
mod memory_bounds;
mod resident_parity;
mod filters_and_dimensions;

use parity_corpus::*;

use std::sync::Arc;

use persistence_kit::{
    BackendConfiguration, EstateConfiguration, ResidencyHint, SqliteStorage, Storage,
};
use synapsekit::engine::float_scan::{distance_from_bytes, FloatScanTopK};
use synapsekit::engine::metric::FloatMetric;
use synapsekit::engine::payload::VectorPayload;
use synapsekit::{VectorMatch, VectorPayloadInput, VectorStore};
use uuid::Uuid;

use crate::alloc_probe;

const FILED_AT: i64 = 1_700_000_000;
const SCAN_MODEL: &str = "scan-model";

/// Deterministic floats in [-1, 1) (SplitMix64), so every run scans the
/// identical table.
struct FloatSource(u64);

impl FloatSource {
    fn next_float(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^= z >> 31;
        (z >> 40) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
    }

    fn vector(&mut self, dim: usize) -> Vec<f32> {
        (0..dim).map(|_| self.next_float()).collect()
    }
}

/// A store over an on-disk SQLite file with the given residency. The HNSW
/// threshold is far above any corpus here, so no graph is involved.
fn sqlite_store(dir: &tempfile::TempDir, name: &str, hint: ResidencyHint) -> VectorStore {
    let path = dir.path().join(name).to_string_lossy().to_string();
    let mut cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    );
    cfg.residency_hint = hint;
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(cfg).expect("open SQLite storage"));
    VectorStore::open_with_hnsw_threshold(storage, 1_000_000).expect("open store")
}

fn float_input(item_id: &str, vector_index: u32, floats: &[f32]) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item_id.to_string(),
        vector_index,
        payload: VectorPayload::from_f32(floats),
        model_id: SCAN_MODEL.to_string(),
        model_version: "1".to_string(),
        filed_at_ms: FILED_AT,
    }
}

/// Peak-memory fixture rows and the shape fixture's vector width. 600 rows of 1024
/// floats is 2.4 MiB of payload: several times the scan's page budget, so a
/// scan that materialised the table would show it in its heap.
const SHAPE_ROWS: usize = 600;
const SHAPE_DIM: usize = 1024;

/// Fill a diskBacked store with `rows` distinct vectors of `SHAPE_DIM`
/// floats, and return it with a probe.
fn shape_fixture(dir: &tempfile::TempDir, rows: usize) -> (VectorStore, Vec<f32>) {
    let store = sqlite_store(dir, "shape.db", ResidencyHint::DiskBacked);
    let mut source = FloatSource(0x5CA7_9E2F);
    for chunk_start in (0..rows).step_by(200) {
        let batch: Vec<VectorPayloadInput> = (chunk_start..(chunk_start + 200).min(rows))
            .map(|i| float_input(&format!("item-{i:05}"), 0, &source.vector(SHAPE_DIM)))
            .collect();
        store.add_payloads(&batch).expect("add_payloads");
    }
    let probe = source.vector(SHAPE_DIM);
    (store, probe)
}

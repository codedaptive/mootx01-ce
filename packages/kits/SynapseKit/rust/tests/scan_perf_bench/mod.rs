//! Scan benchmarks (ignored by default; run in release).
//!
//! Two benchmarks, each over data shaped like a multi-model estate: every
//! item id carries one vector per model, so the models' rows interleave in
//! item-id order (the order the resident array and the table scan see them).
//!
//! - `float_table_scan_bench`: the diskBacked float table scan
//!   (`find_nearest_float` under `ResidencyHint::DiskBacked`) over a SQLite
//!   store. Reports wall time and, through the allocation probe, the
//!   allocations and peak live heap bytes of one scan.
//! - `model_scoped_binary_scan_bench`: a model-scoped `find_nearest` on the
//!   resident binary lane (brute-force engine; the corpus stays under the MIH
//!   threshold), which scans the model's slots of the one shared array.
//!
//! Run:
//!   make test-one DIR=packages/kits/SynapseKit/rust \
//!     CARGO_TEST_ARGS="--release --test main scan_perf_bench:: -- --ignored --nocapture"
//!
//! Optional env: SCAN_BENCH_ROWS (items per model), SCAN_BENCH_DIM (float
//! dimension), SCAN_BENCH_MODELS (model count), SCAN_BENCH_RUNS (timed runs).

mod float_table_scan;
mod model_scoped_binary_scan;

use std::sync::Arc;
use std::time::Instant;

use engram_lib::Engram;
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, ResidencyHint, SqliteStorage, Storage,
};
use synapsekit::engine::metric::FloatMetric;
use synapsekit::engine::payload::VectorPayload;
use synapsekit::{VectorPayloadInput, VectorStore};
use uuid::Uuid;

use crate::alloc_probe;

const FILED_AT: i64 = 1_700_000_000;

fn env_usize(name: &str, default: usize) -> usize {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(default)
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    /// Uniform in [-1, 1).
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0
    }
}

fn model_ids(models: usize) -> Vec<String> {
    (0..models).map(|m| format!("bench-model-{m}")).collect()
}

/// Median and minimum of `samples` in milliseconds.
fn median_and_min_ms(samples: &mut [f64]) -> (f64, f64) {
    samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
    (samples[samples.len() / 2], samples[0])
}

fn sqlite_storage(path: &str, hint: ResidencyHint) -> Arc<dyn Storage> {
    let mut cfg = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    );
    cfg.residency_hint = hint;
    Arc::new(SqliteStorage::new(cfg).expect("open SQLite storage"))
}

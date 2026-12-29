//! Float-lane tests for the `VectorStore`.
//!
//! Covers:
//!   • `embed_float` on the EmbeddingProvider (override + default opt-out)
//!   • float vector round-trip through the store (write → find_nearest_float)
//!   • find_nearest_float exactness vs a hand-computed small case
//!   • resident float index rebuild after a fresh store opens on the same
//!     storage (process-restart simulation; the float lane has no sidecar so
//!     it rebuilds from the `vectors` table, the source of truth)
//!   • the deterministic cross-language rank-identity fixture
//!
//! Float determinism note (SYNAPSEKIT_SPEC §5): the float lane is reproducible
//! within one build/config but NOT four-way bit-identical. These tests assert
//! RANK order, never bit-identical cosine values. The rank fixture below is
//! part of the cross-language rank-identity gate; it must stay identical across
//! ports.

mod embed_float;
mod ranking;
mod reopen;

use std::sync::Arc;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use uuid::Uuid;
use synapsekit::{engine::metric::FloatMetric, EmbeddingProvider, FloatSimHashEmbeddingProvider, VectorPayload, VectorStore};

const FILED_AT: i64 = 1_700_000_000;

fn fresh_store() -> VectorStore {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    VectorStore::open(storage).expect("open")
}

fn add_float(store: &VectorStore, item_id: &str, floats: &[f32], model_id: &str) {
    let payload = VectorPayload::from_f32(floats);
    store
        .add_payload(item_id, 0, &payload, model_id, "1", FILED_AT)
        .expect("add float payload");
}

// ── Shared cross-language rank fixture ──────────────────────────────────────

/// Five 4-d vectors plus a probe; cosine ranking is unambiguous (no ties) so
/// every port MUST produce the identical item-ID order.
///
/// Probe = [1, 1, 0, 0]. Expected cosine-nearest order:
///   v_ab=[2,2,0,0] cos 1.000 · v_a=[1,0,0,0] cos 0.707 ·
///   v_ad=[3,0,0,1] cos 0.671 · v_d=[0,0,0,5] cos 0.000 ·
///   v_neg=[-1,-1,0,0] cos -1.000  →  ab, a, ad, d, neg
const RANK_MODEL: &str = "rank-model";
const RANK_PROBE: [f32; 4] = [1.0, 1.0, 0.0, 0.0];
const RANK_EXPECTED_ORDER: [&str; 5] = ["v_ab", "v_a", "v_ad", "v_d", "v_neg"];
/// FARTHEST (anti-similarity) order — the most DISSIMILAR first. Distances are
/// all distinct (no ties), so this is the exact reverse of
/// `RANK_EXPECTED_ORDER`.
const RANK_EXPECTED_FARTHEST_ORDER: [&str; 5] = ["v_neg", "v_d", "v_ad", "v_a", "v_ab"];
fn rank_vectors() -> Vec<(&'static str, Vec<f32>)> {
    vec![
        ("v_a", vec![1.0, 0.0, 0.0, 0.0]),
        ("v_ab", vec![2.0, 2.0, 0.0, 0.0]),
        ("v_ad", vec![3.0, 0.0, 0.0, 1.0]),
        ("v_d", vec![0.0, 0.0, 0.0, 5.0]),
        ("v_neg", vec![-1.0, -1.0, 0.0, 0.0]),
    ]
}

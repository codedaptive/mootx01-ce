//! Shared conformance vector for the float lane's `DenseHit::raw_distance`:
//! ../Tests/Conformance/float_raw_distance_order.json (Swift reads the same
//! file in FloatRawDistanceOrderConformanceTests.swift).
//!
//! A float lane stores its f32 distance in `raw_distance` in order-preserving
//! integer form (SPEC B-13f): the bit pattern for a non-negative value, the
//! bit pattern with its non-sign bits flipped for a negative value, and -0.0
//! as +0.0. Integer order then equals float order, and the encoding is
//! lossless. The fixture's dot-metric search holds negative, zero and
//! near-tied distances (0.5 and 0.5 + 2^-20 differ by about 1e-6), each exact
//! in f32 whatever the summation order, so both ports must report the same
//! order, the same raw values and the same decoded distances.
//!
//! It also pins the `VectorMatch.distance` the store reports for those hits:
//! the decoded distance × 10 000, rounded, on the resident-index path and the
//! table-scan path alike.

mod dot_order;
mod store_match_distance;

use std::path::PathBuf;
use std::sync::Arc;

use persistence_kit::{inmemory::InMemoryStorage, Storage};
use serde_json::Value;
use synapsekit::engine::{DenseHit, DenseIndex, DenseMetric, FloatBruteForceIndex, VectorRecordKey};
use synapsekit::{engine::metric::FloatMetric, VectorPayload, VectorStore};
use uuid::Uuid;

const FILED_AT: i64 = 1_700_000_000;

struct Candidate {
    item_id: String,
    vector: Vec<f32>,
}

struct Expected {
    item_id: String,
    raw: i32,
    distance_bits: u32,
    vector_match_distance: i32,
}

struct Fixture {
    model_id: String,
    model_version: String,
    probe: Vec<f32>,
    candidates: Vec<Candidate>,
    expected_nearest: Vec<Expected>,
    expected_farthest_order: Vec<String>,
}

/// Floats are written as "0x…" IEEE-754 bit patterns so no JSON number
/// parsing is in play.
fn hex32(v: &Value) -> u32 {
    let s = v.as_str().expect("hex field must be a string");
    assert!(s.starts_with("0x"), "hex field must start with 0x: {s}");
    u32::from_str_radix(&s[2..], 16).expect("hex field must parse")
}

fn floats(v: &Value) -> Vec<f32> {
    v.as_array().expect("float array").iter().map(|b| f32::from_bits(hex32(b))).collect()
}

fn load_root() -> Value {
    // CARGO_MANIFEST_DIR is SynapseKit/rust/; the fixture lives one level up
    // under Tests/Conformance/.
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Conformance/float_raw_distance_order.json");
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    serde_json::from_str(&raw).expect("fixture JSON must parse")
}

fn load_fixture() -> Fixture {
    let root = load_root();
    let s = &root["search"];
    assert_eq!(s["metric"].as_str(), Some("dot"));
    Fixture {
        model_id: s["model_id"].as_str().expect("model_id").to_string(),
        model_version: s["model_version"].as_str().expect("model_version").to_string(),
        probe: floats(&s["probe_bits"]),
        candidates: s["candidates"].as_array().expect("candidates").iter()
            .map(|c| Candidate {
                item_id: c["item_id"].as_str().expect("item_id").to_string(),
                vector: floats(&c["vector_bits"]),
            })
            .collect(),
        expected_nearest: s["expected_nearest"].as_array().expect("expected_nearest").iter()
            .map(|e| Expected {
                item_id: e["item_id"].as_str().expect("item_id").to_string(),
                raw: e["raw"].as_i64().expect("raw") as i32,
                distance_bits: hex32(&e["distance_bits"]),
                vector_match_distance: e["vector_match_distance"].as_i64().expect("vm") as i32,
            })
            .collect(),
        expected_farthest_order: s["expected_farthest_order"].as_array().expect("farthest").iter()
            .map(|v| v.as_str().expect("id").to_string())
            .collect(),
    }
}

fn built_index(fx: &Fixture) -> FloatBruteForceIndex {
    let payloads: Vec<VectorPayload> =
        fx.candidates.iter().map(|c| VectorPayload::from_f32(&c.vector)).collect();
    let keys: Vec<VectorRecordKey> = fx.candidates.iter()
        .map(|c| VectorRecordKey::new(&c.item_id, 0, &fx.model_id, &fx.model_version))
        .collect();
    let mut idx = FloatBruteForceIndex::new();
    idx.build(&payloads, &keys).expect("build");
    idx
}

fn ids(hits: &[DenseHit]) -> Vec<String> {
    hits.iter().map(|h| h.key.item_id.clone()).collect()
}

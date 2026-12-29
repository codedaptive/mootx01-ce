//! Shared conformance vector for the binary (Hamming) lane's top-K
//! boundary: ../Tests/Conformance/hamming_topk_boundary_ties.json.
//!
//! The vector holds 300 fingerprints built around one probe so that a large
//! tie group straddles the K-th position: K=10 cuts inside a 45-way tie at
//! distance 2, K=80 cuts inside a 50-way tie at distance 4 (four byte-identical
//! payload pairs inside that group exercise the item_id backstop). Insertion
//! order is a deterministic shuffle, so an engine that keeps the first-arrived
//! members of the tie group, or a heap that drops the secondary keys, returns
//! a different subset than the expected list.
//!
//! Every engine in this port must return exactly the expected ordered list per
//! SYNAPSEKIT_SPEC B-6 — distance ASC, vec_hash ASC (FNV-1a 64 over the 32
//! wire bytes), then the full key ASC (item_id first):
//!   • BruteForceIndex (the oracle),
//!   • MIHIndex at m=16 and m=4,
//!   • VectorStore::find_nearest on the brute-force tier and on the MIH tier
//!     (MIH forced active below the default threshold via mih_threshold = 1).
//! The lists are pinned to this shared fixture, not to any engine's output.

mod fixture_consistency;
mod engine_top_k;

use engram_lib::{Engram, EngramLib};
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use serde_json::Value;
use std::path::PathBuf;
use std::sync::Arc;
use synapsekit::engine::mih::{MIHBandCount, MIHIndex};
use synapsekit::{BruteForceIndex, DenseIndex, DenseMetric, VectorPayload, VectorRecordKey, VectorStore};
use uuid::Uuid;

// ── Fixture ──────────────────────────────────────────────────────────────────

struct Candidate {
    item_id: String,
    engram: Engram,
}

struct Expected {
    item_id: String,
    distance: i32,
    vec_hash: u64,
}

struct Case {
    k: usize,
    boundary_distance: i32,
    tie_group_size: usize,
    expected: Vec<Expected>,
}

struct Fixture {
    model_id: String,
    model_version: String,
    probe: Engram,
    candidates: Vec<Candidate>,
    cases: Vec<Case>,
}

/// The fixture writes every 64-bit block and hash as a "0x…" hex string so no
/// JSON parser's number range is in play.
fn hex64(v: &Value) -> u64 {
    let s = v.as_str().expect("hex field must be a string");
    assert!(s.starts_with("0x"), "hex field must start with 0x: {s}");
    u64::from_str_radix(&s[2..], 16).expect("hex field must parse")
}

fn engram(v: &Value) -> Engram {
    let blocks = v.as_array().expect("blocks must be an array");
    assert_eq!(blocks.len(), 4);
    Engram::new(hex64(&blocks[0]), hex64(&blocks[1]), hex64(&blocks[2]), hex64(&blocks[3]))
}

fn load_fixture() -> Fixture {
    // CARGO_MANIFEST_DIR is SynapseKit/rust/; the fixture lives one level up
    // under Tests/Conformance/ (same layout as GeniusLocusKit's fixtures).
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../Tests/Conformance/hamming_topk_boundary_ties.json");
    let raw = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let root: Value = serde_json::from_str(&raw).expect("fixture JSON must parse");
    let candidates = root["candidates"]
        .as_array()
        .expect("candidates")
        .iter()
        .map(|c| Candidate {
            item_id: c["item_id"].as_str().expect("item_id").to_string(),
            engram: engram(&c["blocks"]),
        })
        .collect();
    let cases = root["cases"]
        .as_array()
        .expect("cases")
        .iter()
        .map(|c| Case {
            k: c["k"].as_u64().expect("k") as usize,
            boundary_distance: c["boundary_distance"].as_i64().expect("boundary_distance") as i32,
            tie_group_size: c["tie_group_size"].as_u64().expect("tie_group_size") as usize,
            expected: c["expected"]
                .as_array()
                .expect("expected")
                .iter()
                .map(|e| Expected {
                    item_id: e["item_id"].as_str().expect("item_id").to_string(),
                    distance: e["distance"].as_i64().expect("distance") as i32,
                    vec_hash: hex64(&e["vec_hash"]),
                })
                .collect(),
        })
        .collect();
    Fixture {
        model_id: root["model_id"].as_str().expect("model_id").to_string(),
        model_version: root["model_version"].as_str().expect("model_version").to_string(),
        probe: engram(&root["probe"]),
        candidates,
        cases,
    }
}

fn record_key(item_id: &str, f: &Fixture) -> VectorRecordKey {
    VectorRecordKey::new(item_id, 0, f.model_id.as_str(), f.model_version.as_str())
}

/// Compare an engine's ordered (item_id, distance) list against the expected
/// list; on divergence, name the first differing position with both sides so
/// the failure reads as a tie-order diagnosis, not a bare inequality.
fn assert_ordered_list(got: &[(String, i32)], expected: &[Expected], context: &str) {
    assert_eq!(
        got.len(),
        expected.len(),
        "{context}: returned {} hits, expected exactly K={}",
        got.len(),
        expected.len()
    );
    for (pos, (g, e)) in got.iter().zip(expected.iter()).enumerate() {
        assert!(
            g.0 == e.item_id && g.1 == e.distance,
            "{context}: first divergence at position {pos}: got {} d={}, expected {} d={}",
            g.0, g.1, e.item_id, e.distance
        );
    }
}

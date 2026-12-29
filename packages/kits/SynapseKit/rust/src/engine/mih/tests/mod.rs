//! Unit tests of `MIHIndex`: the shared helpers here, the tests in the child
//! modules.

use super::*;
use crate::engine::brute_force::BruteForceIndex;
use crate::engine::metric::DenseMetric;
use crate::engine::payload::{VectorKind, VectorPayload};
use crate::engine::resident_store::ResidentArrayStore;
use engram_lib::Engram;

// ── Helper constructors ──────────────────────────────────────────────────

fn engram_payload(b0: u64, b1: u64, b2: u64, b3: u64) -> VectorPayload {
    let e = Engram::new(b0, b1, b2, b3);
    let mut bytes = vec![0u8; 32];
    bytes[0..8].copy_from_slice(&e.block0.to_le_bytes());
    bytes[8..16].copy_from_slice(&e.block1.to_le_bytes());
    bytes[16..24].copy_from_slice(&e.block2.to_le_bytes());
    bytes[24..32].copy_from_slice(&e.block3.to_le_bytes());
    VectorPayload { kind: VectorKind::Binary, dim: 256, bytes, scale: None }
}

fn zero_payload() -> VectorPayload { engram_payload(0, 0, 0, 0) }

fn key(item_id: &str) -> VectorRecordKey {
    VectorRecordKey::new(item_id, 0, "model-a", "1")
}

/// Assert two DenseHit slices are bit-for-bit identical.
fn assert_hits_identical(mih: &[DenseHit], brute: &[DenseHit], ctx: &str) {
    assert_eq!(mih.len(), brute.len(),
        "{ctx}: count mismatch mih={} brute={}", mih.len(), brute.len());
    for (i, (m, b)) in mih.iter().zip(brute.iter()).enumerate() {
        assert_eq!(m.key.item_id, b.key.item_id,
            "{ctx} hit[{i}]: item_id mih={} brute={}", m.key.item_id, b.key.item_id);
        assert_eq!(m.raw_distance, b.raw_distance,
            "{ctx} hit[{i}]: dist mih={} brute={}", m.raw_distance, b.raw_distance);
    }
}

/// Simple deterministic xorshift64 PRNG.
fn xorshift64(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

// ── Scratch sidecar helper ───────────────────────────────────────────────

/// A sidecar path inside its own scratch directory. The caller binds the
/// returned `TempDir` for the whole test: dropping it, on return or on
/// panic, removes the sidecar and any temp files written beside it.
fn scratch_vec() -> (tempfile::TempDir, std::path::PathBuf) {
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().unwrap();
    let path = scratch.path().join("mih.vec");
    (scratch, path)
}

/// Build (vecs, keys) from a live snapshot (non-tombstoned slots only).
fn live_from_snapshot(
    snap: &crate::engine::resident::ResidentVectorArray,
) -> (Vec<VectorPayload>, Vec<VectorRecordKey>) {
    let live_vecs: Vec<VectorPayload> = (0..snap.count)
        .filter(|&i| !snap.is_tombstoned(i))
        .map(|i| VectorPayload {
            kind: VectorKind::Binary,
            dim: 256,
            bytes: snap.vector_bytes(i).to_vec(),
            scale: None,
        })
        .collect();
    let live_keys: Vec<VectorRecordKey> = (0..snap.count)
        .filter(|&i| !snap.is_tombstoned(i))
        .map(|i| snap.keys[i].clone())
        .collect();
    (live_vecs, live_keys)
}


mod brute_force_gate;
mod bulk_build;
mod cumulative_choose_parity;
mod deep_k;
mod errors;
mod fuzz;
mod k_max;
mod persistence;
mod same_item_id;
mod spec_vectors;

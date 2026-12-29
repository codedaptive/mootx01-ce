//! Unit tests of `BruteForceIndex`: the shared helpers here, the tests in
//! the child modules.

use super::*;
use crate::engine::metric::DenseMetric;
use crate::engine::payload::{VectorKind, VectorPayload};
use engram_lib::Engram;

/// Build a 32-byte binary payload from an Engram (4×u64 LE).
/// Accesses Fingerprint256 fields directly (block0..block3 are pub fields).
fn engram_payload(e: &Engram) -> VectorPayload {
    let mut bytes = vec![0u8; 32];
    bytes[0..8].copy_from_slice(&e.block0.to_le_bytes());
    bytes[8..16].copy_from_slice(&e.block1.to_le_bytes());
    bytes[16..24].copy_from_slice(&e.block2.to_le_bytes());
    bytes[24..32].copy_from_slice(&e.block3.to_le_bytes());
    VectorPayload { kind: VectorKind::Binary, dim: 256, bytes, scale: None }
}

fn key(item_id: &str) -> VectorRecordKey {
    VectorRecordKey::new(item_id, 0, "model-a", "1")
}

fn zero_engram() -> Engram { Engram::new(0, 0, 0, 0) }
fn zero_payload() -> VectorPayload { engram_payload(&zero_engram()) }

mod conformance_gate;
mod index_behaviour;
mod mih_vectors;

//! Unit tests of `ResidentArrayStore`: the shared helpers here, the tests in
//! the child modules.

use super::*;
use crate::engine::brute_force::BruteForceIndex;
use crate::engine::metric::DenseMetric;
use crate::engine::payload::{VectorKind, VectorPayload};
use crate::engine::seam::DenseIndex;
use engram_lib::Engram;
use std::fs;

fn engram_payload(e: &Engram) -> VectorPayload {
    let mut bytes = vec![0u8; 32];
    bytes[0..8].copy_from_slice(&e.block0.to_le_bytes());
    bytes[8..16].copy_from_slice(&e.block1.to_le_bytes());
    bytes[16..24].copy_from_slice(&e.block2.to_le_bytes());
    bytes[24..32].copy_from_slice(&e.block3.to_le_bytes());
    VectorPayload { kind: VectorKind::Binary, dim: 256, bytes, scale: None }
}

fn engram_bytes(e: &Engram) -> Vec<u8> {
    let p = engram_payload(e);
    p.bytes
}

fn key(item_id: &str) -> VectorRecordKey {
    VectorRecordKey::new(item_id, 0, "model-a", "1")
}

fn zero_engram() -> Engram { Engram::new(0, 0, 0, 0) }

/// A sidecar path inside its own scratch directory. The caller binds the
/// returned `TempDir` for the whole test: dropping it, on return or on
/// panic, removes the sidecar and any temp files written beside it.
fn tmp_path() -> (tempfile::TempDir, PathBuf) {
    let scratch = tempfile::Builder::new().prefix("synapsekit-test-").tempdir().unwrap();
    let path = scratch.path().join("estate.vec");
    (scratch, path)
}

mod append_without_copy;
mod format_rejection;
mod model_major;
mod rebuild_and_stale;
mod round_trip;
mod sidecar_format;
mod temp_files;

//! Engine types for SynapseKit.
//!
//! Foundation types (hit, key, metric, payload, resident, seam) are shared by
//! every index. A new field on any of them is a change to the shared
//! types (with a spec update), not a local addition.
//!
//! `BruteForceIndex` is the binary conformance oracle; `ResidentArrayStore` is
//! the on-disk `.vec` sidecar.
//!
//! `MIHIndex` is exact sub-linear Hamming k-NN via Multi-Index Hashing, gated
//! against `BruteForceIndex` in conformance tests.
//!
//! `FloatBruteForceIndex` is the exact float32 index and the float lane's
//! oracle. Dense-embedding k-NN is a SynapseKit concern; persistence-kit owns
//! no vector engine.
//!
//! `HNSWIndex` is approximate float-lane NN via Hierarchical Navigable Small
//! World graphs (Malkov & Yashunin 2018). It activates at/above 5,000 vectors
//! per modelID partition; `FloatBruteForceIndex` remains the oracle and the
//! active index below the threshold. Farthest queries always use
//! `FloatBruteForceIndex`.

// Foundation types
pub mod hit;
pub mod key;
pub mod metric;
pub mod payload;
pub mod resident;
pub mod seam;

// Binary brute-force oracle + sidecar persistence
pub mod brute_force;
pub mod resident_cell;
pub mod resident_store;

// Binary MIH (Multi-Index Hashing) sub-linear exact Hamming k-NN
pub mod mih;

// Float lane implementations
pub mod float_brute_force;

// Float lane table scan (diskBacked and admission-refused path): paging,
// byte-level scoring and the bounded top-k
pub mod float_scan;

// Float lane HNSW approximate nearest-neighbour index
pub mod hnsw_index;

// Binary ColBERT MaxSim late interaction (Exact-A exhaustive scorer)
pub mod max_sim;

// Foundation re-exports
pub use hit::{DenseHit, LaneTag};
pub use key::VectorRecordKey;
pub use metric::{BinaryMetric, DenseMetric, FloatMetric};
pub use payload::{VectorKind, VectorPayload};
pub use resident::{ModelPartitionEntry, ResidentVectorArray};
pub use seam::{DenseIndex, IndexKind, MetadataFilter, SearchDirection};
// Binary brute-force re-exports
pub use brute_force::BruteForceIndex;
pub use resident_cell::ResidentCell;
pub use resident_store::ResidentArrayStore;
// Binary MIH re-exports
pub use mih::{MIHBandCount, MIHIndex};
// Float brute-force re-exports
pub use float_brute_force::FloatBruteForceIndex;
// HNSW re-exports
pub use hnsw_index::{GraphRow, HNSWIndex, HNSW_DEFAULT_THRESHOLD};
// MaxSim re-exports
pub use max_sim::{MaxSimHit, MaxSimScorer};

/// FNV-1a 64 over a byte slice — the `vec_hash` content-derived tie key
/// (SYNAPSEKIT_SPEC B-6), shared by the binary and float engines.
/// Same content → same deterministic embedding → same bytes → same hash,
/// so tied candidates order identically across estate provisionings
/// (item UUIDs do not). Standard FNV-1a offset basis and prime.
pub(crate) fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[cfg(test)]
mod tie_break_tests {
    /// Golden pin: the vec_hash of Fingerprint256::new(1, 0, 0, 0)'s wire bytes is
    /// this exact literal. A drift here means tie orders have silently diverged
    /// from the shared conformance vectors.
    #[test]
    fn fnv1a64_golden_pin() {
        let e = substrate_types::fingerprint256::Fingerprint256::new(1, 0, 0, 0);
        assert_eq!(super::fnv1a64(&e.wire_bytes()), 0x0729_5d91_aa94_b524);
    }
}

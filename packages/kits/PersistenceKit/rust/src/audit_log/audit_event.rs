//! `AuditEvent`: the flat Rust form of one audit record.

use crate::types::RowKey;
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Primitives such as SimHash, Hamming distance, OR-reduce, Fingerprint256 ops,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-log fold,
// Bradley-Terry update, NMF, FFT and eigenvalue centrality are listed in
// docs/engineering/HARNESS_REFERENCE.md and already live in substrate-types,
// substrate-kernel, or substrate-ml. See packages/libs/Substrate{Types,Kernel,ML}/AGENTS.md.
// ─────────────────────────────────────────────────────────────────
use substrate_types::hlc::HLC;

#[derive(Debug, Clone)]
pub struct AuditEvent {
    pub event_id: RowKey,
    pub estate_uuid: RowKey,
    pub row_id: RowKey,
    pub hlc: HLC,
    pub verb: String,
    pub before_adjective: Option<i64>,
    pub before_operational: Option<i64>,
    pub before_provenance: Option<i64>,
    pub after_adjective: i64,
    pub after_operational: i64,
    pub after_provenance: i64,
    pub before_lattice_anchor: Option<u64>,
    pub after_lattice_anchor: u64,
    /// Q-ID pointer of the lattice anchor (0 = null). Stored alongside the
    /// UDC code so the varied per-content concept survives the round trip —
    /// without it the matrix O/T lanes collapse to the uniform UDC class.
    /// The substrate LatticeAnchor (udc + qid) is carried in full by these fields.
    pub before_lattice_qid: Option<u64>,
    pub after_lattice_qid: u64,
    pub actor: String,
    /// Human-readable reason for the mutation, persisted in the `reason`
    /// column of `_storagekit_audit`. None when the caller supplied no
    /// reason; stored as nullable TEXT.
    pub reason: Option<String>,
}

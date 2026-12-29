// matrix/matrix.rs — F, C, O, T family.
//
// The coordinate types, update semantics, decay, and rebuild-from-audit-log
// path are checked bit-for-bit against the shared test vectors.

// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────

mod matrix_co_occur_key;
mod matrix_field_cell;
mod matrix_temporal_key;
mod matrix_tier;
mod matrix_value_coord;

#[cfg(test)]
mod decayed_projection_tests;

pub use matrix_co_occur_key::MatrixCoOccurKey;
pub use matrix_field_cell::MatrixFieldCell;
pub use matrix_temporal_key::MatrixTemporalKey;
pub use matrix_tier::MatrixTier;
pub use matrix_value_coord::MatrixValueCoord;

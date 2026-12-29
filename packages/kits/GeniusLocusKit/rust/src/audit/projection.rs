// audit/projection.rs — Deterministic current-state and asOf
// projection over the unified audit log.
//
// Last-writer-wins per field-path, HLC ordered, tier-scoped per-row keying.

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

mod audit_projection_fold;
mod unified_projection;
mod unified_projection_key;
mod unified_row_projection;

pub use audit_projection_fold::AuditProjectionFold;
pub use unified_projection::UnifiedProjection;
pub use unified_projection_key::UnifiedProjectionKey;
pub use unified_row_projection::UnifiedRowProjection;

// audit/recovery.rs — Rebuild-from-audit recovery.
//
// The log's CRDT properties (cookbook §5.1, §5.4) make the rebuild deterministic
// and order-independent.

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

mod audit_recovery;
mod audit_recovery_divergence;
mod audit_recovery_result;
mod row_mismatch;

pub use audit_recovery::AuditRecovery;
pub use audit_recovery_divergence::AuditRecoveryDivergence;
pub use audit_recovery_result::AuditRecoveryResult;
pub use row_mismatch::RowMismatch;

// audit_parity.rs — Conformance vectors for the unified audit log
// against the Swift reference.
//
// Each vector is shared with the Swift counterpart in
// `UnifiedAuditLogTests.swift`. When a vector changes here it must
// change there too, and vice versa. The conformance contract:
// identical inputs produce identical content hashes and identical
// projections.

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

mod as_of;
mod entry_id;
mod forged_rejection;
mod log_merge;
mod projection;
mod recovery;
mod row_state;
mod sha256_vectors;
mod support;

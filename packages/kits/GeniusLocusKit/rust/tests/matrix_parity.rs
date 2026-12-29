// matrix_parity.rs — Rust-side conformance tests for the matrix tier.
//
// Matrix tier. The same canonical vectors that the Swift
// `MatrixTierTests` exercise are used here so the two legs stay
// numerically aligned. Substrate-mathematics §8 and cookbook §6 fix
// the semantics; these tests fix the byte-for-byte expectations.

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

mod incremental_hydration;
mod rebuild_calibration_nmf;
mod rebuild_temporal;
mod support;
mod temporal_filters;
mod temporal_incremental;
mod tier_cells;

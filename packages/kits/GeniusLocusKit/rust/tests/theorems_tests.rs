// theorems_tests.rs — Rust mirror of the theorem
// demonstrations. The Swift reference is
// `Tests/GeniusLocusKitTests/TheoremsTests.swift`.
//
// These fixtures demonstrate model-version degradation, audit recovery,
// memory corrections and provenance filtering over the substrate primitives
// shipped on the Rust side
// (`UnifiedAuditLog`, `AuditProjectionFold`). The inputs and expected
// shape match the Swift fixture so a conformance audit can compare the
// two side by side.
//
// Conformance fixtures only. No production source changed.
//
// Pieces: Theorem 4 in `model_version`, 6 in `storage_fidelity`, 7 in
// `corrections`, 8 in `provenance`; shared entry builders in `support`.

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

mod corrections;
mod model_version;
mod provenance;
mod storage_fidelity;
mod support;

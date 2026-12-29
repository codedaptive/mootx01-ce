// training/pipeline.rs — enrichment pipeline.
//
// Folds the post-watermark audit-log tail into the matrix tier
// through the same surfaces the rebuild path uses
// (`MatrixTier::apply_capture`). Bundles entries by
// (tier, row, hlc) so the co-occurrence walk sees every fingerprint
// field of a row together. The watermark is returned to the caller
// for incremental ticks.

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

mod enrichment_pass_result;
mod enrichment_pipeline;

pub use enrichment_pass_result::EnrichmentPassResult;
pub use enrichment_pipeline::EnrichmentPipeline;

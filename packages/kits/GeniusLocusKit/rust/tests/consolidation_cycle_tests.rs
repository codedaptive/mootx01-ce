// Consolidation sweep + vague recall — Rust twin of the Swift
// ConsolidationCycleTests acceptance set (SPEC_CONSOLIDATION_VAGUE_RECALL):
// the act (with AC-5 surface), idempotence, D5 minimum, D3 quiet gate,
// AC-3 K/M bounds, §5.1 fold-in, §5.2 defrag.
//
// Determinism mirrors the Swift suite: capture at NOW; sweep with an
// injected now 91 days later so the D1/D2 gate passes; trace ABSENCE
// satisfies D3 (the ratified semantics).

mod epoch_milliseconds;
mod reference_expansion;
mod support;
mod sweep;
mod vague_lineage;

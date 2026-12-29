// recall_hybrid_shape_parity.rs
//
// Rust pins for the lane columns a Hybrid or CorpusOnly hit carries, and for
// the lane roster of the Hybrid path. Parity peer of Swift
// RecallHybridShapeTests; the two files pin the same values.
//
// Contract (GENIUSLOCUSKIT_SPEC 3.5.0): under every scoring, a hit returned by
// Hybrid or CorpusOnly recall carries PER-SIGNAL lane columns. `locus` is the
// locus ramp `(frontier_k - rank) / frontier_k` when the locus lane supplied
// the hit, `bm25` is the BM25 score when the BM25 lane supplied it, `vector` is
// the Hamming similarity `(256 - distance) / 256` when the vector lane supplied
// it, and each column is 0 where its lane did not supply the hit. `final_score`
// is the fused or merged score and the ranking reads it alone. The Hybrid path
// fuses the locus, BM25 and vector lanes and no other: a drawer only a tunnel
// would reach is not a Hybrid candidate.
//
// Tests:
//  1. hybrid_rrf_hits_carry_per_signal_columns: four drawers, two with the
//     query word, two in the vector store. Under Hybrid `Rrf` the hit every
//     lane supplied, the hits two lanes supplied and the locus-only hit each
//     carry their lanes' own scores and 0 elsewhere.
//  2. hybrid_raw_hits_carry_per_signal_columns: the same estate under `Raw`.
//  3. corpus_only_rrf_hits_carry_per_signal_columns: the same estate under
//     CorpusOnly `Rrf`: `locus` is 0 on every hit, the BM25-only and
//     vector-only hits carry one column, the locus-only drawer is absent.
//  4. hybrid_rrf_does_not_supply_graph_only_candidates: a drawer outside the
//     locus frontier reached only by a tunnel from the newest drawer is absent
//     from Hybrid `Rrf` hits and lane ranks; the UnionBest graph lane reaches
//     it (control), so the fixture is real.
//
// This file is also loaded by `#[path]` from the integration program, so each
// piece is declared with an explicit path that resolves from either program.

#[path = "recall_hybrid_shape_parity/corpus_only.rs"]
mod corpus_only;
#[path = "recall_hybrid_shape_parity/graph_lane.rs"]
mod graph_lane;
#[path = "recall_hybrid_shape_parity/hybrid_columns.rs"]
mod hybrid_columns;
#[path = "recall_hybrid_shape_parity/signal_log.rs"]
mod signal_log;
#[path = "recall_hybrid_shape_parity/support.rs"]
mod support;

pub(crate) use support::four_drawer_estate;

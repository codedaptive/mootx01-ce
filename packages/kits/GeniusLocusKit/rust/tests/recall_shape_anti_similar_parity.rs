// recall_shape_anti_similar_parity.rs
//
// Parity tests for 6b-modifiers-antisim: RecallShape.anti_similar_lanes wired
// into the unionBest dense lane. Mirrors Swift RecallShapeAntiSimilarTests.swift.
//
// Anti-similarity (FARTHEST objective) changes WHICH candidates the dense store
// returns (the most dissimilar), then forwards them into the same RRF/consensus
// fold. Observable design — dense PROVENANCE under frontierK truncation:
//
//   The dense lane retrieves only its top `frontier_k` sources (pinned to the
//   floor 64). With a corpus LARGER than 64, nearest keeps the most-similar
//   sources and DROPS the most-dissimilar tail; farthest keeps the most-
//   dissimilar sources. A tail drawer carries `vectorDense:<model_id>`
//   provenance ONLY when its lane is anti-similar — a signal a reweighting
//   (which never changes WHICH sources are retrieved) cannot produce.
//
//   (a) an anti-similar lane surfaces the most-dissimilar drawer.
//   (b) DISTINCTNESS: anti-similar+positive (the dissimilar drawer GAINS dense
//       provenance) vs nearest+negative weight (it does NOT — never retrieved).
//   (c) anti-similar composes with a signed weight.
//   (d) back-compat: nil vs empty anti_similar_lanes is byte-identical.
//
// MONOTONIC cosine spread: a drawer's direction is [cos θ, sin θ, 0…] with θ
// proportional to its token COUNT, so "most dissimilar" is unambiguous (no
// cosine ties). Mirrors the Swift fixture so both ports drop the same tail.

// The integration program loads this file by path, so each piece names its
// file explicitly (a plain `mod` would resolve beside this file there).

#[path = "recall_shape_anti_similar_parity/support.rs"]
mod support;
#[path = "recall_shape_anti_similar_parity/dense_tail.rs"]
mod dense_tail;
#[path = "recall_shape_anti_similar_parity/back_compat.rs"]
mod back_compat;

pub(crate) use support::large_estate;

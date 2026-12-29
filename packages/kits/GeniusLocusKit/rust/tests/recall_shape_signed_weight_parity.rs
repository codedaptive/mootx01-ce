// recall_shape_signed_weight_parity.rs
//
// Parity tests for the 6b-modifiers-core RecallShape signed-weight fusion ENGINE,
// mirroring Swift RecallShapeSignedWeightTests.swift.
//
// RecallShape makes the coordinator's RRF fusion STEERABLE by signed per-lane
// weights without changing the fusion algorithm. On the hybrid lane
// (locus + bm25 + hamming) these tests prove:
//
//   (a) nil-shape back-compat — an absent shape (or an all-1.0 shape) is
//       byte-identical to the unweighted fusion.
//   (b) exclusion — a lane weighted 0 drops that lane's votes entirely.
//   (c) suppression — a lane weighted < 0 DEMOTES a candidate it ranks high.
//   (d) leave-one-out — nulling one signal removes only that signal's votes.
//   (e) frontierK override — the shape can widen/narrow the pool, clamped.
//
// Exclusion (w=0) and suppression (w<0) are DISTINCT and tested separately.
// Anti-similarity (true farthest-K) is decomposed to 6b-modifiers-antisim and is
// NOT exercised here.
//
// The integration program loads this file by path, so each piece names its
// file explicitly (a plain `mod` would resolve beside this file there).

#[path = "recall_shape_signed_weight_parity/support.rs"]
mod support;
#[path = "recall_shape_signed_weight_parity/exclusion_suppression.rs"]
mod exclusion_suppression;
#[path = "recall_shape_signed_weight_parity/leave_one_out.rs"]
mod leave_one_out;
#[path = "recall_shape_signed_weight_parity/frontier_k.rs"]
mod frontier_k;

pub(crate) use support::{estate_with_drawers, CONTENTS};

// recall_shape_union_best_parity.rs
//
// Parity tests for 6b-modifiers-core-2: RecallShape steering wired into the
// unionBest lane — the ONLY lane where the per-signal DENSE float signals fuse.
// Mirrors Swift RecallShapeUnionBestTests.swift.
//
// 6b-modifiers-core wired RecallShape into the corpusOnly + hybrid RRF lanes, but
// the `dense:<model_id>` weights did NOTHING in unionBest. These tests prove the
// dense weights now steer the dense signals, and that the fixed lanes are
// shape-steerable in the unionBest weighted-column score too. A two-provider
// corpus (minilm-v6, mpnet-base-v2) gives two distinct dense signals:
//
//   (a) exclusion of one dense signal (`dense:<model_id>`=0) removes exactly that
//       signal's votes from the consensus (provenance no longer names it).
//   (b) suppression of a dense signal (`<0`) demotes a drawer it ranks high.
//   (c) leave-one-out determinism — nulling one dense signal twice is identical.
//   (d) a fixed-lane exclusion (`bm25`=0) zeroes bm25's column in unionBest.
//   (e) nil-shape == all-ones-shape is byte-identical in unionBest (back-compat).
//
// The planted providers mirror recall_scored_parity/dense_fan_out.rs's minilm/mpnet configs so
// the per-signal cosine ordering is deterministic across the Swift/Rust ports.

// This file is also loaded by `#[path]` from the integration program, so each
// piece is declared with an explicit path that resolves from either program.

#[path = "recall_shape_union_best_parity/dense_signals.rs"]
mod dense_signals;
#[path = "recall_shape_union_best_parity/matrix_aware.rs"]
mod matrix_aware;
#[path = "recall_shape_union_best_parity/signal_log.rs"]
mod signal_log;
#[path = "recall_shape_union_best_parity/support.rs"]
mod support;

pub(crate) use support::{two_provider_estate, QUERY};

// recall_scored_parity.rs
//
// Parity and correctness tests for the GLK Rust scored recall type system
// and EstateCoordinator::recall_scored.
//
// Swift reference: Sources/GeniusLocusKit/RecallDirector/*.swift.
//
// Lettered groups of tests (A, B, C, E below; D, F and H after E; each piece
// under recall_scored_parity/ names the group it holds):
//
// GROUP A — type-shape parity with Swift.
//   A-1  GLKRecallMode raw values match Swift enum cases.
//   A-2  GLKRecallScoring raw values match Swift enum cases.
//   A-3  RecallEvidencePath raw values match Swift enum cases.
//   A-4  RecallFallbackPolicy discriminants are structurally correct.
//   A-5  RecallScoreVector::locus(v) sets locus=v, all others 0, final=v.
//   A-6  RecallWeights::UNIFORM sets four 0.25 weights, three 0.0 fields.
//   A-7  RecallPlan carries effective_mode, frontier_k, and weights.
//   A-8  GLKRecallRequest::new defaults match Swift (hybrid, matrixAware, 12).
//   A-9  GLKRecallResult.drawers() returns only non-None drawers.
//   A-10 RecallUnionProfile::ZERO has all fields at 0.0.
//
// GROUP B — coordinator.recall_scored behaviour.
//   B-1  locusOnly mode returns correct hit count and evidence source.
//   B-2  locusOnly scoring: locus=1.0, final=1.0 for every hit.
//   B-3  locusOnly mode with limit < available rows returns exactly limit hits.
//   B-4  locusOnly mode on empty estate returns empty hits.
//   B-5  stale handle raises EstateNotOpen before plan computation.
//   B-6  frontier_k formula: min(max(limit * 4, 64), 256).
//   B-7  RANKING PROOF: scored (rrf/matrixAware) ranks differently from raw
//         for the same locusOnly-ordered content. This is the acceptance test
//         for scored recall. It produces a deterministically different
//         ordering than substring/raw.
//   B-8  hybrid mode is structurally present and returns a GLKRecallResult.
//   B-9  unionBest mode populates union_profile (non-None).
//   B-10 recall_scored does not change coordinator.recall output for same frame.
//
// GROUP C — BM25 and vector lane contributions (real hybrid recall).
//   C-1  BM25 lane contributes: after the drawer is indexed and the corpus
//         registered, hybrid recall
//         with a matching query produces hits with score.bm25 > 0.
//   C-2  BM25 lane source evidence: hits from BM25 lane carry CorpusBm25 source.
//   C-3  Corpus-only mode returns CorpusBm25 hits without LocusBitmap source.
//   C-4  Without registration, hybrid fuses its locus lane alone
//         (bm25=0, vector=0 in all hit scores).
//   C-5  BM25 lane with empty query_text produces no BM25 contribution.
//   C-6  Vector lane contributes: after the drawer is indexed and the corpus
//         and vector store registered, hybrid recall with matching query produces hits with score.vector > 0.
//   C-7  UnionBest with registered corpus+vector populates union_profile.
//
// GROUP E — P1 fail-loud degradation contract (force-injection tests).
//   Mirrors the Swift RecallDirectorDegradation suite (13 tests across RecallDirectorDegradationTests and its split-out siblings; 2 Rust stages).
//   E-1  forced vectorHamming.findNearest failure:
//         - degraded_stages contains "vectorHamming.findNearest"
//         - query survives (recall_scored returns Ok)
//         - no VectorHamming evidence on any hit (score.vector == 0, no VectorHamming source)
//         - "absent evidence" (empty vector list) is DISTINGUISHABLE from "stage failed"
//           via non-empty degraded_stages
//   E-2  forced corpus.embed failure:
//         - degraded_stages contains "corpus.embed"
//         - query survives (recall_scored returns Ok)
//         - no VectorHamming evidence on any hit
//         - "absent evidence" is DISTINGUISHABLE from "stage failed"
//   E-3  happy path with corpus+vector registered: degraded_stages is empty.
//   E-4  forced vectorHamming failure with locusOnly mode: not applicable —
//         locusOnly does not attempt the vector lane; degraded_stages is empty.
//
// GROUP D — dense_lane_status parity with Swift GLKRecallResult.denseLaneStatus
//   (dense_lane_status.rs, dense_lane_status_failures.rs; D-1 to D-8).
//
// GROUP F — MatrixAware scoring with a registered MatrixTier, and LocusKit
//   recall internal-read failure surfacing (matrix_aware_scoring.rs,
//   matrix_aware_columns.rs, locus_read_failures.rs).
//
// GROUP H — scoring-fallback disposition parity: each mode+scoring combo that
//   falls back names its fallback (scoring_fallback.rs; H-1 to H-6), the
//   no-corpus CorpusOnly and Hybrid recalls (no_corpus_parity.rs), and the
//   dense lane's per-signal fan-out (dense_fan_out.rs).
//
// This file is also loaded by `#[path]` from the integration program, so each
// piece is declared with an explicit path that resolves from either program.

#[path = "recall_scored_parity/bm25_lane.rs"]
mod bm25_lane;
#[path = "recall_scored_parity/dense_fan_out.rs"]
mod dense_fan_out;
#[path = "recall_scored_parity/dense_lane_status.rs"]
mod dense_lane_status;
#[path = "recall_scored_parity/dense_lane_status_failures.rs"]
mod dense_lane_status_failures;
#[path = "recall_scored_parity/forced_stage_failures.rs"]
mod forced_stage_failures;
#[path = "recall_scored_parity/locus_only.rs"]
mod locus_only;
#[path = "recall_scored_parity/locus_read_failures.rs"]
mod locus_read_failures;
#[path = "recall_scored_parity/matrix_aware_columns.rs"]
mod matrix_aware_columns;
#[path = "recall_scored_parity/matrix_aware_scoring.rs"]
mod matrix_aware_scoring;
#[path = "recall_scored_parity/no_corpus_parity.rs"]
mod no_corpus_parity;
#[path = "recall_scored_parity/no_degraded_stages.rs"]
mod no_degraded_stages;
#[path = "recall_scored_parity/scored_modes.rs"]
mod scored_modes;
#[path = "recall_scored_parity/scoring_fallback.rs"]
mod scoring_fallback;
#[path = "recall_scored_parity/support.rs"]
mod support;
#[path = "recall_scored_parity/trace_budget.rs"]
mod trace_budget;
#[path = "recall_scored_parity/type_shape_raw_values.rs"]
mod type_shape_raw_values;
#[path = "recall_scored_parity/type_shape_structs.rs"]
mod type_shape_structs;
#[path = "recall_scored_parity/vector_lane.rs"]
mod vector_lane;

pub(crate) use support::open_wired_estate;

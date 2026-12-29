// recall_frame_gated_scoring.rs
//
// Rust regression tests for RD-01: frame-filtering must gate scoring/tiebreak
// content, not just the final hit set.
//
// Mirrors the Swift RecallFrameGatedScoringTests. The Rust coordinator path
// (recall_scored_multi_lane) contains the same oracle: before the fix,
// `locus_content_by_id` was populated by an unframed get_drawers call, so
// restricted/secret drawers' content entered the BM25/vector content-sort
// tiebreak. After the fix, the population call uses get_drawers_matching_frame,
// so frame-excluded content never enters the tiebreak map.
//
// Test A (drop): restricted drawer absent from default-frame recall.
// Test B (multi-drop): multiple restricted drawers all absent; admissible all present.
// Test C (content-oracle invariance): two estates with identical admissible content
//         but different restricted decoy content must produce identical recall results.
// Test D (frame override): explicit SensitivityAtMost(.Restricted) surfaces the
//         restricted drawer, proving the exclusion is frame-driven (RD-01 §F2).
//
// Pieces: A, B and the withheld-count test in `restricted_absent`; C in
// `content_oracle`; D in `frame_override`; shared setup in `support`.

mod content_oracle;
mod frame_override;
mod restricted_absent;
mod support;

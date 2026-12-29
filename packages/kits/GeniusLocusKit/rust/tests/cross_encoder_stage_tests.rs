//! The retrieval-time cross-encoder column. Mirrors Swift
//! CrossEncoderStageTests.swift and CrossEncoderStageDirectorTests.swift:
//!
//!   spans     — the windowed fallback and the span-row path select bounded,
//!               non-empty texts; empty content selects nothing.
//!   director  — on a 200-drawer in-memory estate: a None directive is
//!               byte-identical; bypass only attaches a report; apply reaches
//!               the registered scorer, scores the cross column for the pool
//!               (the union of every lane's winners), lets the Ranker's
//!               CrossRerank formula lead with the scored rows, re-cuts to
//!               the caller's limit and reports applied; the manifest limits
//!               clamp; an unknown profile, missing query text, missing model
//!               and a failing scorer degrade with their reason; close drops
//!               the scorer.
//!   packaged  — with MOOT_CROSS_ENCODER_ASSETS, MOOT_ONNX_ENCODER_ASSETS and
//!               ORT_DYLIB_PATH set (and the `cross-encoder` feature on) the
//!               real classifier loads once through the product's resolver on
//!               the default runtime, and the apply reports `onnx`.
//!
//! The integration program loads this file by path, so each piece names its
//! file explicitly (a plain `mod` would resolve beside this file there).

#[path = "cross_encoder_stage_tests/support.rs"]
mod support;
#[path = "cross_encoder_stage_tests/span_selection.rs"]
mod span_selection;
#[path = "cross_encoder_stage_tests/director_apply.rs"]
mod director_apply;
#[path = "cross_encoder_stage_tests/degrades.rs"]
mod degrades;
// The scorer-factory seam exists only with both features on.
#[cfg(all(feature = "test-seams", feature = "cross-encoder"))]
#[path = "cross_encoder_stage_tests/scorer_load.rs"]
mod scorer_load;
#[path = "cross_encoder_stage_tests/scorer_slot.rs"]
mod scorer_slot;
#[path = "cross_encoder_stage_tests/summary_line.rs"]
mod summary_line;
#[cfg(feature = "cross-encoder")]
#[path = "cross_encoder_stage_tests/packaged.rs"]
mod packaged;

pub(crate) use support::open_estate;

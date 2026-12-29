// codechi:test rit
// GROUP F (locus internal reads): a failed LocusKit recall internal read
// surfaces a named `locus.*` degraded stage; a genuine empty recall does not.
// Past 150 lines: these five GROUP F locus-read tests are one behaviour, kept in one file.

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::recall::{
    GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin,
};
use locus_kit::filter::{Filter, RecallFrame};

use crate::attached_corpus::register_attached;

use super::support::{cap_frame, make_corpus_for_test, open_one, NOW};

// ---------------------------------------------------------------------------
// GROUP F — LocusKit recall internal-read failure surfacing (P0-5 sites 1-5)
// ---------------------------------------------------------------------------
//
// A failed LocusKit recall internal read (liveRows / room-fingerprints /
// room-drawer / bitmap-eval) must surface a named `locus.*` degraded stage in
// the GLK result, distinguishable from a GENUINE-EMPTY estate (no stage). The
// fault is injected on the underlying locus_kit::Estate via its single-use
// seam, reached through EstateCoordinator::estate_for. Mirrors the Swift
// LocusRecallInternalReadDegradationTests suite.

use locus_kit::estate::RecallInternalRead;

/// Capture one drawer so the locus lane has a row when healthy.
fn seed_one(coord: &mut EstateCoordinator, h: &genius_locus_kit::handle::EstateHandle) {
    coord
        .capture(h, cap_frame("locus internal read probe content", "room-a"), NOW)
        .expect("capture");
}

#[test]
fn f1_locus_only_live_rows_failure_surfaces_stage() {
    let (mut coord, h) = open_one();
    seed_one(&mut coord, &h);
    coord
        .estate_for(&h)
        .unwrap()
        .set_test_force_internal_read_error(Some(RecallInternalRead::LiveRows));

    // Empty chain → non-pruning scan (liveRows). LocusOnly mode.
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall must survive");

    assert!(
        result.degraded_stages.contains(&"locus.liveRows.readFailed".to_string()),
        "a failed locus read must surface its stage; got: {:?}",
        result.degraded_stages
    );
    assert!(result.hits.is_empty(), "failed read yields no hits — but the stage proves FAILED != empty");
}

#[test]
fn f2_locus_only_bitmap_eval_failure_surfaces_stage() {
    let (mut coord, h) = open_one();
    seed_one(&mut coord, &h);
    coord
        .estate_for(&h)
        .unwrap()
        .set_test_force_internal_read_error(Some(RecallInternalRead::BitmapEval));

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall must survive");

    assert!(
        result.degraded_stages.contains(&"locus.bitmapEval.failed".to_string()),
        "got: {:?}",
        result.degraded_stages
    );
}

#[test]
fn f3_hybrid_live_rows_failure_surfaces_stage() {
    let (mut coord, h) = open_one();
    seed_one(&mut coord, &h);

    let corpus = make_corpus_for_test(&coord, &h);
    register_attached(&mut coord, &h, corpus);
    coord
        .estate_for(&h)
        .unwrap()
        .set_test_force_internal_read_error(Some(RecallInternalRead::LiveRows));

    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::Hybrid,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    )
        .with_query_text("probe");
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall must survive");

    assert!(
        result.degraded_stages.contains(&"locus.liveRows.readFailed".to_string()),
        "hybrid must surface the locus read failure; got: {:?}",
        result.degraded_stages
    );
}

#[test]
fn f4_union_best_live_rows_failure_surfaces_stage() {
    let (mut coord, h) = open_one();
    seed_one(&mut coord, &h);
    coord
        .estate_for(&h)
        .unwrap()
        .set_test_force_internal_read_error(Some(RecallInternalRead::LiveRows));

    // No corpus/vector registered: UnionBest runs its full pipeline over the
    // locus and graph lanes, so the locus read still runs.
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::UnionBest,
        GLKRecallScoring::Rrf,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall must survive");

    assert!(
        result.degraded_stages.contains(&"locus.liveRows.readFailed".to_string()),
        "unionBest must surface the locus read failure; got: {:?}",
        result.degraded_stages
    );
}

#[test]
fn f5_genuine_empty_records_no_locus_stage() {
    // Healthy estate, no fault armed. A locusOnly recall must record NO locus.*
    // stage — empty is not failure.
    let (mut coord, h) = open_one();
    seed_one(&mut coord, &h);
    let req = GLKRecallRequest::new(
        RecallFrame::new(vec![Filter::Unconfirmed]),
        GLKRecallMode::LocusOnly,
        GLKRecallScoring::Raw,
        5,
        RecallFallbackPolicy::FailClosed,
        RecallOrigin::Internal,
    );
    let result = coord.recall_scored(&h, req, NOW + 1).expect("recall");

    assert!(
        !result.degraded_stages.iter().any(|s| s.starts_with("locus.")),
        "a genuine recall must record no locus.* failure stage; got: {:?}",
        result.degraded_stages
    );
}

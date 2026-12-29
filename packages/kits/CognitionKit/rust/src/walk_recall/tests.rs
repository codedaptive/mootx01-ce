// codechi:test rit
use super::*;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::Filter;
use std::collections::HashMap;

use crate::precise_recall::{run as run_precise_recall, DEFAULT_POOL as STAGE2_DEFAULT_POOL};
use crate::shaped_recall::run as run_shaped;

use super::is_confident::EPS;

// CK-WR-RS-1: empty score list is not confident (escalate).
#[test]
fn stop_criterion_empty_is_not_confident() {
    assert!(!is_confident(&[]), "empty list must not be confident");
}

// CK-WR-RS-2: single score is confident (stop).
#[test]
fn stop_criterion_single_is_confident() {
    assert!(is_confident(&[0.8]), "single result must be confident");
    assert!(is_confident(&[0.0]), "single zero must be confident");
}

// CK-WR-RS-3: high topGap (≥ 0.25) → confident.
#[test]
fn stop_criterion_high_gap_is_confident() {
    // topGap = (0.9 - 0.6) / 0.9 ≈ 0.333 ≥ 0.25 → confident.
    assert!(is_confident(&[0.9, 0.6, 0.4]));
    // topGap exactly at threshold: (0.8 - 0.6) / 0.8 = 0.25 → confident.
    assert!(is_confident(&[0.8, 0.6]));
}

// CK-WR-RS-4: low topGap (below 0.25) → not confident (escalate).
#[test]
fn stop_criterion_low_gap_is_not_confident() {
    // topGap = (0.8 - 0.78) / 0.8 = 0.025 < 0.25 → not confident.
    assert!(!is_confident(&[0.8, 0.78, 0.76]));
    // All equal: topGap = 0 → not confident.
    assert!(!is_confident(&[0.5, 0.5, 0.5]));
}

// CK-WR-RS-5: the stop threshold and EPS equal the AriaMcpKit constants.
#[test]
fn stop_threshold_matches_swift_high_margin() {
    // Copied from RecallDiscrimination.HIGH_MARGIN (0.25) and EPS in AriaMcpKit.
    assert_eq!(STOP_THRESHOLD, 0.25_f64);
    assert_eq!(EPS, 1e-9_f64);
}

// CK-WR-RS-6: Stage 1 returns rows but is not confident, so the ladder
// escalates and returns Stage 2's rows. The Swift twin is
// `walkRecallEscalatesWhenStage1RowsAreNotConfident` (WalkRecallTests.swift),
// with the same contents, query and limit on scripted reads; this port has
// no read seam, so the estate is live and in memory.
//
// Stage 1 scores rank r as 1 / (61 + r) (session_hybrid_fusion, no window or
// speaker boost here), so with three rows topGap = (1/61 - 1/62) / (1/61)
// = 1/62 ≈ 0.016 < 0.25: not confident.
#[test]
fn walk_recall_escalates_when_stage1_rows_are_not_confident() {
    use std::sync::Arc;

    use locus_kit::drawer_operational::CaptureChannel;
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
    use locus_kit::frames::CaptureFrame;

    const NOW: i64 = 1_700_000_000_000;
    let query = "learning rate optimization";
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let h = coord.open(store, OwnerCredentials::new("owner"), 0, 100).unwrap();
    let contents = [
        "Hyperparameter tuning with Bayesian optimization.",
        "Gradient descent convergence in sparse networks.",
        "Learning rate schedules for transformer fine-tuning.",
    ];
    for (i, content) in contents.iter().enumerate() {
        let frame = CaptureFrame::new(*content, CaptureChannel::Typed, "ledger", LatticeAnchor::udc("94"), "alice", "test-v1");
        coord.capture(&h, frame, NOW + i as i64 * 1_000).unwrap();
    }
    let node_names = HashMap::new();
    let recall_now = NOW + 10_000;

    // Premise: Stage 1 alone has at least two rows and is not confident.
    let stage1 = run_shaped(&coord, &h, query, STAGE1_PRESET, Filter::Unconfirmed, STAGE1_POOL, recall_now, &node_names, None)
        .unwrap();
    assert!(stage1.matches.len() >= 2, "Stage 1 must return rows; got {:?}", stage1.matches);
    let stage1_scores: Vec<f64> = stage1.matches.iter().map(|m| m.score).collect();
    assert!(!is_confident(&stage1_scores), "Stage 1 must not be confident; scores {stage1_scores:?}");

    let outcome = run(&coord, &h, query, Filter::Unconfirmed, 3, recall_now, &node_names).unwrap();
    let stage2 = run_precise_recall(
        &coord, &h, query, Filter::Unconfirmed, 3, STAGE2_DEFAULT_POOL, Some(STAGE2_COMPOSITION), recall_now, &node_names,
    )
    .unwrap();

    assert_eq!(outcome.stage, WalkStage::Stage2PreciseHamming);
    assert!(!outcome.stopped_early);
    assert!(!stage2.is_empty(), "Stage 2 must return rows");
    assert_eq!(outcome.matches, stage2);
    // The returned rows are Stage 2's, not Stage 1's: the scores differ.
    let outcome_scores: Vec<f64> = outcome.matches.iter().map(|m| m.score).collect();
    assert_ne!(outcome_scores, stage1_scores.into_iter().take(3).collect::<Vec<f64>>());
}

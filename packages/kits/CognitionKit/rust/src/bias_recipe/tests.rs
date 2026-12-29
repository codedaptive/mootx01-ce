// codechi:test rit
use super::*;

use locus_kit::frames::MutationKind;
use super::support::{NOW, capture, coord_with_parent};

// CK-BI-1: the estate over-weights philosophy and never touches finance;
// against a balanced reference, philosophy is bias-for and finance is the
// most-avoided bias-against. End-to-end over a real estate.
#[test]
fn ck_bi1_for_and_against_representation() {
    let (coord, h) = coord_with_parent();
    let mut philosophy_node = String::new();
    for _ in 0..4 {
        let d = capture(&coord, &h, "philosophy");
        philosophy_node = d.parent_node_id;
    }
    let cooking_d = capture(&coord, &h, "cooking");
    let cooking_node = cooking_d.parent_node_id;
    // "never-captured-node" has no matching parentNodeId — appears as bias-against.
    let reference = vec![
        (philosophy_node.clone(), 1.0),
        (cooking_node, 1.0),
        ("never-captured-node".to_string(), 1.0),
    ];

    let report = run_bias(&coord, &h, &reference, NOW).expect("bias");
    assert!(
        report.biased_for.iter().any(|b| b.label == philosophy_node),
        "over-weighted → for"
    );
    assert!(
        report
            .biased_against
            .iter()
            .any(|b| b.label == "never-captured-node"),
        "never-captured → against"
    );
    assert_eq!(
        report.biased_against.last().unwrap().label,
        "never-captured-node"
    );
}

// CK-BI-2: withdrawing memories from a room registers a dismissal rate,
// which is "bias against" you enacted.
#[test]
fn ck_bi2_withdrawal_is_dismissal() {
    let (coord, h) = coord_with_parent();
    let d1 = capture(&coord, &h, "doubts");
    let doubts_node = d1.parent_node_id.clone();
    let _d2 = capture(&coord, &h, "doubts");
    capture(&coord, &h, "doubts");
    coord
        .withdraw(&h, &d1.id, Some("reconsidered"), NOW)
        .expect("withdraw");

    let ref_vec = vec![(doubts_node.clone(), 1.0)];
    let report = run_bias(&coord, &h, &ref_vec, NOW).expect("bias");
    let doubts = report
        .dismissal
        .iter()
        .find(|(room, _)| room == &doubts_node);
    assert!(doubts.is_some(), "the withdrawn room shows dismissal");
    assert!(
        doubts.unwrap().1 > 0.0,
        "dismissal rate is positive: {:?}",
        doubts
    );
}

// CK-BI-3: learned preference reads curation choices. Confirming a room's
// memories makes it preferred, withdrawing another's makes it disfavored,
// and an untouched room sits at neutral between them.
#[test]
fn ck_bi3_confirm_and_withdraw_drive_learned_preference() {
    let (coord, h) = coord_with_parent();
    // "kept": captured then confirmed (endorsed).
    let mut kept_node = String::new();
    for _ in 0..3 {
        let d = capture(&coord, &h, "kept");
        kept_node = d.parent_node_id;
        coord
            .mutate_at(&h, &d.id, MutationKind::Confirm, None, NOW)
            .expect("confirm");
    }
    // "dropped": captured then withdrawn (dismissed).
    let mut dropped_node = String::new();
    for _ in 0..3 {
        let d = capture(&coord, &h, "dropped");
        dropped_node = d.parent_node_id;
        coord
            .withdraw(&h, &d.id, Some("reconsidered"), NOW)
            .expect("withdraw");
    }
    // "untouched": captured and left alone (no curation signal).
    let untouched_d = capture(&coord, &h, "untouched");
    let untouched_node = untouched_d.parent_node_id;
    capture(&coord, &h, "untouched");

    let ref_vec = vec![(kept_node.clone(), 1.0)];
    let report = run_bias(&coord, &h, &ref_vec, NOW).expect("bias");
    let learned = &report.learned;

    // Endorsed leads, dismissed trails, neutral sits between.
    let order: Vec<&str> = learned.iter().map(|p| p.label.as_str()).collect();
    assert_eq!(
        order,
        vec![kept_node.as_str(), untouched_node.as_str(), dropped_node.as_str()],
        "curation orders preference"
    );

    let kept = learned.iter().find(|p| p.label == kept_node).unwrap();
    let dropped = learned
        .iter()
        .find(|p| p.label == dropped_node)
        .unwrap();
    let untouched = learned
        .iter()
        .find(|p| p.label == untouched_node)
        .unwrap();
    assert!(
        kept.strength > 0.0,
        "confirmed room preferred: {}",
        kept.strength
    );
    assert!(
        dropped.strength < 0.0,
        "withdrawn room disfavored: {}",
        dropped.strength
    );
    assert!(
        untouched.strength.abs() < 1e-6,
        "uncurated room neutral: {}",
        untouched.strength
    );
    // The raw curation counts round-tripped through the recall frames.
    assert_eq!(kept.endorsements, 3);
    assert_eq!(dropped.dismissals, 3);
}

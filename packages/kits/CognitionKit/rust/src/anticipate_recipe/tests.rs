// codechi:test rit
use super::*;
use super::run_anticipate::without_confirmation_level;

use locus_kit::drawer_operational::{CaptureChannel, ContentKind};
use locus_kit::filter::Filter;
use locus_kit::frames::MutationKind;
use super::support::{NOW, NOW_MS, all, capture, coord_with_parent};

// CK-AC-1: the action→outcome mapping. The channel that captured Code-kind
// memories surfaces as the action for that outcome. No confirmations here;
// CK-AC-3 covers success differentiation.
#[test]
fn ck_ac1_action_outcome_mapping_flows() {
    let (coord, h) = coord_with_parent();
    for _ in 0..3 {
        capture(&coord, &h, CaptureChannel::Typed, ContentKind::Code);
    }
    for _ in 0..2 {
        capture(&coord, &h, CaptureChannel::Voiced, ContentKind::Prose);
    }
    let code = ContentKind::Code.raw_value() as u8;
    let pred = run_anticipate(&coord, &h, all(), code, 5, 1, NOW).expect("anticipate");
    let typed = CaptureChannel::Typed.raw_value() as u8;
    assert!(
        pred.iter().any(|p| p.action == typed),
        "Typed captures produced the Code outcome"
    );
    // The Voiced→Prose action should NOT appear under the Code outcome.
    let voiced = CaptureChannel::Voiced.raw_value() as u8;
    assert!(
        !pred.iter().any(|p| p.action == voiced),
        "Voiced led to Prose, not Code"
    );
}

// CK-AC-2: an outcome never produced yields no predictions (guarded).
#[test]
fn ck_ac2_unseen_outcome_empty() {
    let (coord, h) = coord_with_parent();
    capture(&coord, &h, CaptureChannel::Typed, ContentKind::Code);
    // FingerprintOnly was never captured.
    let unseen = ContentKind::FingerprintOnly.raw_value() as u8;
    let pred = run_anticipate(&coord, &h, all(), unseen, 5, 1, NOW).expect("anticipate");
    assert!(pred.is_empty());
}

// CK-AC-3: success differentiation via the confirm verb. Two channels both
// reach the Code outcome, but Typed captures get confirmed far more often
// than Voiced ones, so Typed ranks above Voiced with a higher success rate.
#[test]
fn ck_ac3_confirmation_differentiates_success() {
    let (coord, h) = coord_with_parent();
    // Typed→Code ×4, confirm 3 (3/4 succeed).
    for i in 0..4 {
        let id = capture(&coord, &h, CaptureChannel::Typed, ContentKind::Code);
        if i < 3 {
            coord
                .mutate_at(&h, &id, MutationKind::Confirm, None, NOW_MS)
                .expect("confirm");
        }
    }
    // Voiced→Code ×4, confirm 1 (1/4 succeed).
    for i in 0..4 {
        let id = capture(&coord, &h, CaptureChannel::Voiced, ContentKind::Code);
        if i < 1 {
            coord
                .mutate_at(&h, &id, MutationKind::Confirm, None, NOW_MS)
                .expect("confirm");
        }
    }

    let code = ContentKind::Code.raw_value() as u8;
    let typed = CaptureChannel::Typed.raw_value() as u8;
    let voiced = CaptureChannel::Voiced.raw_value() as u8;
    let pred = run_anticipate(&coord, &h, all(), code, 5, 1, NOW).expect("anticipate");

    assert_eq!(
        pred[0].action, typed,
        "the more-confirmed action leads for the Code outcome"
    );
    let t = pred
        .iter()
        .find(|p| p.action == typed)
        .expect("typed predicted");
    let v = pred
        .iter()
        .find(|p| p.action == voiced)
        .expect("voiced predicted");
    assert!(
        t.success_rate > v.success_rate,
        "Typed {} > Voiced {}",
        t.success_rate,
        v.success_rate
    );
    // Both action→outcome cells saw all four observations (confirmed +
    // unconfirmed unioned), so the rate is differentiation, not coverage.
    assert_eq!(t.count, 4);
    assert_eq!(v.count, 4);
}

// Security invariant: the recipe owns the confirmation axis, and unconfirmed
// rows are the non-success signal, not a leak. `without_confirmation_level`
// must strip ONLY the confirmation-level filters. The caller's access gate
// (`SensitivityAtMost`) and every other scoping filter must survive, so both
// recalls stay within the caller's clearance.
#[test]
fn without_confirmation_level_preserves_sensitivity_and_other_filters() {
    use locus_kit::adjectives::AdjectiveSensitivity;
    let chain = vec![
        Filter::UserConfirmed,
        Filter::SensitivityAtMost(AdjectiveSensitivity::Elevated),
        Filter::Unconfirmed,
        Filter::InWing("study".to_string()),
        Filter::AutomatedConfirmedOnly,
    ];
    let base = without_confirmation_level(&chain);
    // The input chain carries three confirmation-level filters; the base
    // must drop all of them.
    assert!(!base.iter().any(|f| matches!(
        f,
        Filter::UserConfirmed | Filter::AutomatedConfirmedOnly | Filter::Unconfirmed
    )));
    // The access gate and other scoping filters survive.
    assert!(base.iter().any(|f|
        matches!(f, Filter::SensitivityAtMost(AdjectiveSensitivity::Elevated))),
        "the caller's sensitivity ceiling must NOT be stripped alongside confirmation");
    assert!(base.iter().any(|f| matches!(f, Filter::InWing(w) if w == "study")),
        "wing scoping must survive the confirmation strip");
}

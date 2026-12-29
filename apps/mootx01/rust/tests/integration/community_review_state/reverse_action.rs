//! CommunityReviewCoordinator::reverse_action: reversal and its refusals.
//!
//! Integration group: the coordinator writes review-state.json in a temporary layout directory.

use mootx01_cli::test_support::community::review::*;
use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;
use mootx01_cli::review::ReviewKind;
use serde_json::json;

#[test]
fn b1_r6_applied_action_can_be_reversed() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let session = f.session(ReviewKind::Morning, &unlock());
    assert_eq!(session["actions"][0]["reversalAvailable"], false);
    let (s, a) = session_action(&session);
    assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock()))["outcome"], "applied");
    assert_eq!(f.session(ReviewKind::Morning, &unlock())["actions"][0]["reversalAvailable"], true);
    assert_eq!(sc(f.coordinator.reverse_action(a, s, &unlock())), json!({"outcome":"applied"}));
}
#[test]
fn b1_r7_second_reversal_refused() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, a) = session_action(&f.session(ReviewKind::Morning, &unlock()));
    f.coordinator.apply_action(a, s, &unlock());
    f.coordinator.reverse_action(a, s, &unlock());
    assert_eq!(sc(f.coordinator.reverse_action(a, s, &unlock())), json!({"outcome":"refused","reason":"action-refused"}));
}
#[test]
fn b1_r21_reverse_unapplied_refused() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, a) = session_action(&f.session(ReviewKind::Morning, &unlock()));
    assert_eq!(sc(f.coordinator.reverse_action(a, s, &unlock())), json!({"outcome":"refused","reason":"action-refused"}));
}

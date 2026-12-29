//! CommunityReviewCoordinator::apply_action: applied, alreadyApplied, stale,
//! conflict, refused and failed answers.
//!
//! Integration group: the coordinator writes review-state.json in a temporary layout directory.

use mootx01_cli::test_support::community::review::*;
use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;
use mootx01_cli::review::ReviewKind;
use uuid::Uuid;
use serde_json::json;

#[test]
fn b1_r4_apply_twice_applied_then_already_applied() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, a) = session_action(&f.session(ReviewKind::Morning, &unlock()));
    assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock())), json!({"outcome":"applied"}));
    assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock())), json!({"outcome":"alreadyApplied"}));
}
#[test]
fn b1_r5_apply_after_estate_mutation_is_stale() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, a) = session_action(&f.session(ReviewKind::Morning, &unlock()));
    f.estate.drawers.lock().unwrap().push(drawer(MID, NOW, "New task", "new", Sensitivity::Normal, false));
    assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock())), json!({"outcome":"staleSession"}));
}
#[test]
fn b1_r8_reapply_reversed_after_mutation_conflicts() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, a) = session_action(&f.session(ReviewKind::Morning, &unlock()));
    f.coordinator.apply_action(a, s, &unlock());
    f.coordinator.reverse_action(a, s, &unlock());
    f.estate.drawers.lock().unwrap().push(drawer(MID, NOW, "new", "new", Sensitivity::Normal, false));
    assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock())), json!({"outcome":"conflict","reason":"action-conflict"}));
}
#[test]
fn b1_r11_unknown_session_does_not_mutate_or_read() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    assert_eq!(sc(f.coordinator.apply_action(Uuid::from_u128(1), Uuid::from_u128(2), &unlock())), json!({"outcome":"staleSession"}));
    assert!(!f._dir.join("review-state.json").exists());
    assert_eq!(*f.estate.reads.lock().unwrap(), 0);
    assert!(f.estate.calls.lock().unwrap().is_empty());
}
#[test]
fn b1_r20_unknown_action_refused() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let s = id(&f.session(ReviewKind::Morning, &unlock())["id"]);
    assert_eq!(sc(f.coordinator.apply_action(Uuid::from_u128(1), s, &unlock())), json!({"outcome":"refused","reason":"action-refused"}));
}
#[test]
fn b_8c_narrower_unlock_cannot_apply_or_reverse_owner_action() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, a) = session_action(&f.session(ReviewKind::Morning, &unlock()));
    assert_eq!(sc(f.coordinator.apply_action(a, s, &restricted()))["outcome"], "staleSession");
    assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock()))["outcome"], "applied");
    assert_eq!(sc(f.coordinator.reverse_action(a, s, &restricted()))["outcome"], "refused");
    assert_eq!(sc(f.coordinator.reverse_action(a, s, &unlock()))["outcome"], "applied");
}
#[test]
fn apply_beside_an_admitted_system_drawer_is_applied() {
    let mut drawers = pair(false, Sensitivity::Normal);
    let mut sentinel = drawer(MID, NOW - 3598000, "Capture", "sentinel", Sensitivity::Normal, false);
    sentinel.added_by = "system:capture_choices".into();
    drawers.push(sentinel);
    let f = Fixture::new(drawers);
    let (s, a) = session_action(&f.session(ReviewKind::Morning, &unlock()));
    assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock())), json!({"outcome":"applied"}));
}
#[test]
fn apply_reverse_resolve_fail_when_estate_absent_or_unreadable() {
    let failed = json!({"outcome":"failed","reason":"unexpected-failure"});
    for unreadable in [false, true] {
        let f = Fixture::new(pair(false, Sensitivity::Normal));
        let session = f.session(ReviewKind::Morning, &unlock());
        let (s, a) = session_action(&session);
        let (_, g, c) = group(&session, 0);
        assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock()))["outcome"], "applied");
        if unreadable { *f.estate.read_error.lock().unwrap() = true } else { *f.estate.absent.lock().unwrap() = true }
        assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock())), failed, "apply, unreadable={unreadable}");
        assert_eq!(sc(f.coordinator.reverse_action(a, s, &unlock())), failed, "reverse, unreadable={unreadable}");
        assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), failed, "resolve, unreadable={unreadable}");
        assert!(f.estate.calls.lock().unwrap().is_empty());
    }
}

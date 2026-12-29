//! CommunityReviewCoordinator::resolve_duplicate: tombstoning a group's older
//! drawers under the caller's unlock, and its partial and refused answers.
//!
//! Integration group: the coordinator reads and writes review-state.json in a temporary layout directory.

use mootx01_cli::test_support::community::review::*;
use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;
use mootx01_cli::community::review::CommunityReviewUnlock;
use mootx01_cli::community::review::ReviewExpungeOutcome;
use mootx01_cli::review::ReviewKind;
use serde_json::json;

#[test]
fn b1_r9_duplicate_resolution_and_retry() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 0);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"applied"}));
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"alreadyApplied"}));
    assert_eq!(*f.estate.calls.lock().unwrap(), vec![(OLD.into(), "duplicate-resolution".into(), Sensitivity::Elevated, false, NOW)]);
}
#[test]
fn k1_b_ever_accepted_duplicate_is_refused() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    f.estate.script.lock().unwrap().insert(OLD.into(), Script::Accepted);
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 0);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"refused","reason":"ever-accepted"}));
    assert!(f.estate.drawers.lock().unwrap().iter().all(|d| d.tombstoned_at.is_none()));
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock()))["reason"], "ever-accepted");
}
#[test]
fn b_8c_secret_unlock_resolves_secret_duplicate() {
    let f = Fixture::new(pair(false, Sensitivity::Secret));
    let u = CommunityReviewUnlock::new(Sensitivity::Secret, false);
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &u), 0);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &u)), json!({"outcome":"applied"}));
    assert_eq!(*f.estate.calls.lock().unwrap(), vec![(OLD.into(), "duplicate-resolution".into(), Sensitivity::Secret, false, NOW)]);
}
#[test]
fn b_8c_above_unlock_lineage_skip_is_counted() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    f.estate.script.lock().unwrap().insert(OLD.into(), Script::Outcome(ReviewExpungeOutcome { tombstoned_count: 1, skipped_above_unlock: 1, ..Default::default() }));
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 0);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"partiallyApplied","keptMemoryIDs":[],"skippedCount":1}));
}
#[test]
fn b_8c_restricted_session_cannot_resolve_owner_group() {
    let f = Fixture::new(pair(false, Sensitivity::Secret));
    let owner = CommunityReviewUnlock::new(Sensitivity::Secret, false);
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &owner), 0);
    assert_eq!(f.session(ReviewKind::Morning, &restricted())["duplicateGroups"], json!([]));
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &restricted())), json!({"outcome":"refused","reason":"action-refused"}));
    assert!(f.estate.calls.lock().unwrap().is_empty());
}
#[test]
fn b_8c_private_lineage_skip_is_counted() {
    let f = Fixture::new(pair(true, Sensitivity::Normal));
    f.estate.script.lock().unwrap().insert(OLD.into(), Script::Outcome(ReviewExpungeOutcome { tombstoned_count: 1, skipped_not_exportable: 1, ..Default::default() }));
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &restricted()), 0);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &restricted())), json!({"outcome":"partiallyApplied","keptMemoryIDs":[],"skippedCount":1}));
    assert_eq!(*f.estate.calls.lock().unwrap(), vec![(OLD.into(), "duplicate-resolution".into(), Sensitivity::Elevated, true, NOW)]);
}
#[test]
fn b_8c_raised_duplicate_is_refused_without_expunge() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 0);
    f.estate.drawers.lock().unwrap()[0].adjective_bitmap = 32 << 6;
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"refused","reason":"action-refused"}));
    assert!(f.estate.calls.lock().unwrap().is_empty());
}
#[test]
fn r_dup_a_kept_accepted_drawer_makes_resolution_partial() {
    let mut drawers = pair(false, Sensitivity::Normal);
    drawers.push(drawer(MID, NOW - 3599500, "Research notes", "Middle notes", Sensitivity::Normal, false));
    let f = Fixture::new(drawers);
    f.estate.script.lock().unwrap().insert(OLD.into(), Script::Accepted);
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 0);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"partiallyApplied","keptMemoryIDs":["abcdef00-0000-4000-8000-000000000001"],"skippedCount":0}));
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock()))["outcome"], "alreadyApplied");
}
#[test]
fn f4_resolved_group_disappears_from_rebuilt_session() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 0);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock()))["outcome"], "applied");
    assert_eq!(f.session(ReviewKind::Morning, &unlock())["duplicateGroups"], json!([]));
}
#[test]
fn f4_merge_choice_archives_older_drawer() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 1);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock()))["outcome"], "applied");
    let drawers = f.estate.drawers.lock().unwrap();
    assert_eq!(drawers[0].tombstoned_at, Some(NOW));
    assert_eq!(drawers[1].tombstoned_at, None);
}
#[test]
fn review_expunge_other_error_is_unexpected_failure() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    f.estate.script.lock().unwrap().insert(OLD.into(), Script::Other);
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 0);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"failed","reason":"unexpected-failure"}));
}
#[test]
fn review_refused_sibling_ids_are_lowercased_and_skip_counts_combined() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    f.estate.script.lock().unwrap().insert(OLD.into(), Script::Outcome(ReviewExpungeOutcome { tombstoned_count: 1, refused_sibling_ids: vec![MID.into()], skipped_above_unlock: 2, skipped_not_exportable: 3 }));
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 0);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"partiallyApplied","keptMemoryIDs":["abcdef00-0000-4000-8000-000000000002"],"skippedCount":5}));
}
#[test]
fn resolve_expunges_lowercase_stored_id_as_stored() {
    let f = Fixture::new(vec![
        drawer("abcdef00-0000-4000-8000-000000000001", NOW - 3600000, "Research notes", "Older notes", Sensitivity::Normal, false),
        drawer("abcdef00-0000-4000-8000-000000000003", NOW - 3599000, "Research notes", "Newer notes", Sensitivity::Normal, false),
    ]);
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 0);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"applied"}));
    assert_eq!(f.estate.calls.lock().unwrap()[0].0, "abcdef00-0000-4000-8000-000000000001");
}
#[test]
fn resolve_refuses_generated_at_without_fractional_seconds() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let (s, g, c) = group(&f.session(ReviewKind::Morning, &unlock()), 0);
    rewrite_generated_at(&f, "2026-08-23T09:00:00Z");
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"refused","reason":"action-refused"}));
    assert!(f.estate.calls.lock().unwrap().is_empty());
    // The same instant with fractional seconds and an offset reads, so the
    // session regenerates with the ids it was shown.
    rewrite_generated_at(&f, "2026-08-23T11:00:00.000+02:00");
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock())), json!({"outcome":"applied"}));
}

//! CommunityReviewCoordinator::complete_session: the durable receipt, the
//! refused unknown session and the summary of a completed session.
//!
//! Integration group: the coordinator reads and writes review-state.json in a temporary layout directory.

use mootx01_cli::test_support::community::review::*;
use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;
use mootx01_cli::community::review::CommunityReviewCoordinator;
use mootx01_cli::review::ReviewKind;
use std::sync::Arc;
use uuid::Uuid;
use serde_json::json;

#[test]
fn b1_r10_completion_receipt_survives_restart() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let session = f.session(ReviewKind::Morning, &unlock());
    let receipt = json!({"sessionID":session["id"],"completedAt":"2026-08-23T09:00:00.000Z","summary":"Morning review completed."});
    assert_eq!(sc(f.coordinator.complete_session(id(&session["id"]), &unlock())), json!({"outcome":"completed","receipt":receipt}));
    let reopened = CommunityReviewCoordinator::new(f.estate.clone(), f._dir.path().to_path_buf(), Arc::new(|| NOW));
    assert_eq!(sc(reopened.dashboard(&unlock()))["modes"][0], json!({"kind":"morning","status":"completed","receipt":receipt}));
}
#[test]
fn b1_r18_complete_unknown_session_refused() {
    let f = Fixture::new(vec![]);
    assert_eq!(sc(f.coordinator.complete_session(Uuid::from_u128(1), &unlock())), json!({"outcome":"refused","reason":"action-refused"}));
}
#[test]
fn review_complete_summary_capitalizes_kind_and_pluralizes() {
    let mut drawers = pair(false, Sensitivity::Normal);
    drawers.push(drawer(MID, NOW - 3598000, "Travel plans", "Older travel notes", Sensitivity::Normal, false));
    drawers.push(drawer("ABCDEF00-0000-4000-8000-000000000004", NOW - 3597000, "Travel plans", "Newer travel notes", Sensitivity::Normal, false));
    let f = Fixture::new(drawers.clone());
    let session = f.session(ReviewKind::EndOfDay, &unlock());
    assert_eq!(session["duplicateGroups"].as_array().unwrap().len(), 2);
    let s = id(&session["id"]);
    let first_action = id(&session["actions"][0]["id"]);
    let second_action = id(&session["actions"][1]["id"]);
    assert_eq!(sc(f.coordinator.apply_action(first_action, s, &unlock()))["outcome"], "applied");
    assert_eq!(sc(f.coordinator.reverse_action(first_action, s, &unlock()))["outcome"], "applied");
    assert_eq!(sc(f.coordinator.apply_action(second_action, s, &unlock()))["outcome"], "applied");
    for index in 0..2 {
        let group = &session["duplicateGroups"][index];
        assert_eq!(sc(f.coordinator.resolve_duplicate(id(&group["id"]), id(&group["choices"][0]["id"]), s, &unlock()))["outcome"], "applied");
        // Restore the fake estate snapshot so the next group's fingerprint remains current.
        *f.estate.drawers.lock().unwrap() = drawers.clone();
    }
    assert_eq!(sc(f.coordinator.complete_session(s, &unlock()))["receipt"]["summary"],
        "Endofday review completed with 2 actions and 2 duplicate resolutions.");

    let weekly = Fixture::new(pair(false, Sensitivity::Normal));
    let (session_id, action_id) = session_action(&weekly.session(ReviewKind::Weekly, &unlock()));
    assert_eq!(sc(weekly.coordinator.apply_action(action_id, session_id, &unlock()))["outcome"], "applied");
    assert_eq!(sc(weekly.coordinator.complete_session(session_id, &unlock()))["receipt"]["summary"],
        "Weekly review completed with 1 action.");
}

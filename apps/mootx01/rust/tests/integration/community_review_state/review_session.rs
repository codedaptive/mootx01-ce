// Kept whole under the small-files conversion: one behaviour's tests, under 300 lines.
//! CommunityReviewCoordinator::review_session: generation, resume, the unlock's
//! view of the estate and the blocked answers.
//!
//! Integration group: a review session writes a sidecar in a temporary directory.

use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;
use mootx01_cli::review::ReviewKind;
use mootx01_cli::test_support::community::review::*;
use serde_json::Value;
use serde_json::json;

#[test]
fn review_session_hides_drawers_above_the_unlock() {
    let f = Fixture::new(pair(false, Sensitivity::Restricted));
    let content = sc(f.coordinator.review_session(ReviewKind::Morning, &unlock()));
    assert_eq!(content["session"]["duplicateGroups"], json!([]));
    assert_eq!(content["skippedCount"], 2);
    assert!(f.estate.calls.lock().unwrap().is_empty());
}
#[test]
fn b1_r1_deterministic_regeneration() {
    let a = Fixture::new(pair(false, Sensitivity::Normal));
    let b = Fixture::new(pair(false, Sensitivity::Normal));
    assert_eq!(a.session(ReviewKind::Morning, &unlock()), b.session(ReviewKind::Morning, &unlock()));
}
#[test]
fn b1_r14_review_envelope_and_session_shape() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let result = f.coordinator.review_session(ReviewKind::Morning, &unlock());
    let session = &result["structuredContent"]["session"];
    assert_eq!(result["structuredContent"]["outcome"], "session");
    assert_eq!(session["generatedAt"], "2026-08-23T09:00:00.000Z");
    assert_eq!(session["kind"], "morning");
    assert!(uuid::Uuid::parse_str(session["id"].as_str().unwrap()).is_ok());
    let fingerprint = session["sourceEstateState"].as_str().unwrap();
    let hex = fingerprint.strip_prefix("sha256:").unwrap().strip_suffix(":2").unwrap();
    assert_eq!(hex.len(), 32);
    assert!(hex.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
    assert_eq!(session["completionStatus"], json!({"state":"inProgress"}));
    assert_eq!(session["sections"].as_array().unwrap().len(), 1);
    assert_eq!(session["sections"][0]["title"], "First priorities");
    let items = session["sections"][0]["items"].as_array().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!((&items[0]["subject"], &items[0]["detail"]), (&json!("Research notes"), &json!("Newer notes")));
    assert_eq!((&items[1]["subject"], &items[1]["detail"]), (&json!("Research notes"), &json!("Older notes")));
    let actions = session["actions"].as_array().unwrap();
    assert_eq!(actions.len(), 2);
    for action in actions {
        assert_eq!(action["expectedEffect"], "Mark 'Research notes' as reviewed.");
        assert_eq!(action["isReversible"], true);
        assert_eq!(action["reversalAvailable"], false);
    }
    let groups = session["duplicateGroups"].as_array().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["reason"], "Records share the same canonical subject.");
    assert_eq!(groups[0]["recordIDs"], json!(["abcdef00-0000-4000-8000-000000000003", "abcdef00-0000-4000-8000-000000000001"]));
    assert_eq!(groups[0]["choices"].as_array().unwrap().len(), 2);
    assert_eq!(groups[0]["choices"][0]["description"], "Keep the newer record and archive the older one.");
    assert_eq!(groups[0]["choices"][1]["description"], "Merge content into the newer record and archive the older one.");
    let text: Value = serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(result["content"][0]["type"], "text");
    assert_eq!(text, result["structuredContent"]);
}
#[test]
fn b_8c_session_hides_drawers_above_unlock() {
    let f = Fixture::new(pair(false, Sensitivity::Restricted));
    let session = f.session(ReviewKind::Morning, &unlock());
    assert_eq!(session["duplicateGroups"], json!([]));
    assert_eq!(session["actions"], json!([]));
}
#[test]
fn b_8c_sessions_are_isolated_by_unlock() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let narrow = f.session(ReviewKind::Morning, &restricted());
    assert_eq!(narrow["duplicateGroups"], json!([]));
    let owner = f.session(ReviewKind::Morning, &unlock());
    let (s, g, c) = group(&owner, 0);
    assert_eq!(sc(f.coordinator.resolve_duplicate(g, c, s, &unlock()))["outcome"], "applied");
    assert_eq!(sc(f.coordinator.dashboard(&restricted()))["modes"][0]["sessionID"], narrow["id"]);
    assert_eq!(sc(f.coordinator.complete_session(s, &restricted()))["outcome"], "refused");
    assert_eq!(sc(f.coordinator.complete_session(s, &unlock()))["outcome"], "completed");
}
#[test]
fn f11_system_sentinel_excluded_from_session() {
    let mut drawers = pair(false, Sensitivity::Normal);
    drawers[1].added_by = "system:capture_choices".into();
    drawers[1].subject = Some("System sentinel".into());
    let f = Fixture::new(drawers);
    let session = f.session(ReviewKind::Morning, &unlock());
    assert_eq!(session["sections"][0]["items"].as_array().unwrap().len(), 1);
    assert_eq!(session["actions"].as_array().unwrap().len(), 1);
    assert_eq!(session["sections"][0]["items"][0]["subject"], "Research notes");
    assert_eq!(session["sections"][0]["items"][0]["detail"], "Older notes");
    assert_eq!(session["actions"][0]["expectedEffect"], "Mark 'Research notes' as reviewed.");
    assert_eq!(session["duplicateGroups"], json!([]));
}
#[test]
fn review_session_blocks_on_missing_or_unreadable_estate() {
    let f = Fixture::new(vec![]);
    *f.estate.absent.lock().unwrap() = true;
    assert_eq!(sc(f.coordinator.review_session(ReviewKind::Morning, &unlock())), json!({"outcome":"blocked","reason":"daemon-blocked"}));
    *f.estate.absent.lock().unwrap() = false;
    *f.estate.read_error.lock().unwrap() = true;
    assert_eq!(sc(f.coordinator.review_session(ReviewKind::Morning, &unlock())), json!({"outcome":"blocked","reason":"daemon-blocked"}));
}
#[test]
fn resumed_session_after_estate_change_is_actionable() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let old = f.session(ReviewKind::Morning, &unlock());
    f.estate.drawers.lock().unwrap().push(drawer(MID, NOW, "New task", "new", Sensitivity::Normal, false));
    let resumed = f.session(ReviewKind::Morning, &unlock());
    let (session_id, action_id) = session_action(&resumed);
    assert_ne!(old["id"], resumed["id"]);
    assert_eq!(sc(f.coordinator.apply_action(action_id, session_id, &unlock())), json!({"outcome":"applied"}));
    assert_eq!(sc(f.coordinator.dashboard(&unlock()))["modes"][0]["sessionID"], resumed["id"]);
    assert_eq!(sc(f.coordinator.complete_session(id(&old["id"]), &unlock())), json!({"outcome":"refused","reason":"action-refused"}));
}

#[test]
fn resumed_session_without_change_keeps_its_id() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let session = f.session(ReviewKind::Morning, &unlock());
    let (s, a) = session_action(&session);
    assert_eq!(sc(f.coordinator.apply_action(a, s, &unlock()))["outcome"], "applied");
    let resumed = f.session(ReviewKind::Morning, &unlock());
    assert_eq!(resumed["id"], session["id"]);
    assert_eq!(resumed["actions"][0]["reversalAvailable"], true);
    let again = f.session(ReviewKind::Morning, &unlock());
    assert_eq!(again["id"], resumed["id"]);
    assert_eq!(again["actions"][0]["reversalAvailable"], true);
}

#[test]
fn resume_with_unreadable_generated_at_starts_a_fresh_actionable_session() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    let early = mootx01_cli::community::review::CommunityReviewCoordinator::new(
        f.estate.clone(), f._dir.path().to_path_buf(), std::sync::Arc::new(|| NOW - 60_000),
    );
    let original = sc(early.review_session(ReviewKind::Morning, &unlock()))["session"].clone();
    rewrite_generated_at(&f, "not-a-date");
    let resumed = f.session(ReviewKind::Morning, &unlock());
    let (session_id, action_id) = session_action(&resumed);
    assert_ne!(original["id"], resumed["id"]);
    assert_eq!(sc(f.coordinator.apply_action(action_id, session_id, &unlock())), json!({"outcome":"applied"}));
    assert_eq!(sc(f.coordinator.dashboard(&unlock()))["modes"][0]["sessionID"], resumed["id"]);
}

#[test]
fn session_resume_reencodes_generated_at_and_falls_back_to_now() {
    let f = Fixture::new(pair(false, Sensitivity::Normal));
    f.session(ReviewKind::Morning, &unlock());
    rewrite_generated_at(&f, "2026-08-22T09:00:00Z");
    assert_eq!(f.session(ReviewKind::Morning, &unlock())["generatedAt"], "2026-08-22T09:00:00.000Z");
    rewrite_generated_at(&f, "not a date");
    assert_eq!(f.session(ReviewKind::Morning, &unlock())["generatedAt"], "2026-08-23T09:00:00.000Z");
}

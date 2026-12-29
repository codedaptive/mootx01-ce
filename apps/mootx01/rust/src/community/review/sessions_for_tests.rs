// codechi:test rit
use super::sessions_for;
use crate::community::review::persisted_review_state::PersistedReviewState;
use crate::test_support::community::review::unlock;
use serde_json::json;

#[test]
fn sessions_for_returns_only_scope_and_strips_exact_suffix() {
    let state: PersistedReviewState = serde_json::from_value(json!({"sessions":{
        "first@16":{"kind":"morning","generatedAt":"2026-08-23T09:00:00.000Z","sourceEstateState":"x","appliedActionIDs":[],"reversedActionIDs":[],"resolvedGroupIDs":[],"completionState":"inProgress"},
        "second@16-exportable":{"kind":"weekly","generatedAt":"2026-08-23T09:00:00.000Z","sourceEstateState":"x","appliedActionIDs":[],"reversedActionIDs":[],"resolvedGroupIDs":[],"completionState":"inProgress"},
        "third@16@16":{"kind":"weekly","generatedAt":"2026-08-23T09:00:00.000Z","sourceEstateState":"x","appliedActionIDs":[],"reversedActionIDs":[],"resolvedGroupIDs":[],"completionState":"inProgress"}
    }})).unwrap();
    let sessions: Vec<_> = sessions_for(&state, &unlock()).map(|(id, s)| (id, s.kind.as_str())).collect();
    assert_eq!(sessions, vec![("first", "morning"), ("third@16", "weekly")]);
}

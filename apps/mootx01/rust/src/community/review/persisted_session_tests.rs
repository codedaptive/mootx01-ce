// codechi:test zut
//! The sidecar's stored form of a session.

use super::*;

#[test]
fn sidecar_omits_absent_completion_fields_and_sorts_keys() {
    let session = PersistedSession {
        applied_action_ids: vec!["a".into()],
        completed_at: None,
        completion_state: "inProgress".into(),
        completion_summary: None,
        generated_at: "2026-08-23T09:00:00.000Z".into(),
        kind: "morning".into(),
        resolved_group_ids: vec![],
        reversed_action_ids: vec![],
        source_estate_state: "sha256:x:1".into(),
    };
    let text = serde_json::to_string(&session).unwrap();
    assert_eq!(
        text,
        r#"{"appliedActionIDs":["a"],"completionState":"inProgress","generatedAt":"2026-08-23T09:00:00.000Z","kind":"morning","resolvedGroupIDs":[],"reversedActionIDs":[],"sourceEstateState":"sha256:x:1"}"#
    );
}

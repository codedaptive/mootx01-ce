// codechi:test zit
//! CommunityDispatch's review routes: an unknown review tool, argument refusals
//! and the answers with no coordinator. The route of each tool to the
//! coordinator is in tests/integration/community_review_state/review_dispatch.rs.

use crate::test_support::community::review::*;
use std::sync::Arc;
use serde_json::json;

#[test]
fn review_dispatch_unknown_review_prefixed_tool_is_method_not_found() {
    let coordinator = crate::community::review::CommunityReviewCoordinator::new(
        Arc::new(FakeEstate::default()), std::path::PathBuf::new(), Arc::new(|| NOW),
    );
    let with_coordinator = dispatch().with_review(Arc::new(coordinator));
    let without_coordinator = dispatch();
    for dispatcher in [&with_coordinator, &without_coordinator] {
        let error = dispatcher.dispatch("moot_community_review_nonexistent", &json!({}), &unlock()).unwrap_err();
        assert_eq!(error.code, -32601);
        assert_eq!(error.message, "Method not found: moot_community_review_nonexistent");
    }
}

#[test]
fn b1_r12_unknown_fields_and_invalid_arguments_fail_closed() {
    let d = dispatch();
    let cases = [
        ("dashboard", json!(null), "moot_community_review_dashboard: arguments must be an empty object"),
        ("dashboard", json!({"extra":1}), "moot_community_review_dashboard: unexpected argument field(s): extra"),
        ("session", json!(null), "moot_community_review_session: arguments must be an object"),
        ("session", json!({"kind":"morning","extra":1}), "moot_community_review_session: unknown argument field 'extra'"),
        ("session", json!({"kind":"wrong"}), "moot_community_review_session: 'kind' must be one of: morning, endOfDay, weekly"),
        ("apply", json!({}), "moot_community_review_apply: 'actionID' must be a valid UUID string"),
        ("reverse", json!({}), "moot_community_review_reverse: 'actionID' must be a valid UUID string"),
        ("resolve_duplicate", json!({}), "moot_community_review_resolve_duplicate: 'groupID' must be a valid UUID string"),
        ("resolve_duplicate", json!({"groupID":OLD}), "moot_community_review_resolve_duplicate: 'choiceID' must be a valid UUID string"),
        ("resolve_duplicate", json!({"groupID":OLD,"choiceID":NEW}), "moot_community_review_resolve_duplicate: 'sessionID' must be a valid UUID string"),
        ("complete", json!({}), "moot_community_review_complete: 'sessionID' must be a valid UUID string"),
        ("apply", json!({"actionID":OLD,"sessionID":NEW,"bogus":1}), "moot_community_review_apply: unknown argument field 'bogus'"),
        ("complete", json!({"sessionID":OLD,"extra":1}), "moot_community_review_complete: unknown argument field 'extra'"),
    ];
    for (suffix, args, message) in cases {
        let error = d.dispatch(&format!("moot_community_review_{suffix}"), &args, &unlock()).unwrap_err();
        assert_eq!((error.code, error.message.as_str()), (-32602, message));
    }
}
#[test]
fn b1_r13_missing_coordinator_fails_closed() {
    let d = dispatch();
    for (suffix, args, outcome) in [
        ("dashboard", json!({}), "blocked"), ("session", json!({"kind":"morning"}), "blocked"),
        ("apply", json!({"actionID":OLD,"sessionID":NEW}), "refused"),
        ("reverse", json!({"actionID":OLD,"sessionID":NEW}), "refused"),
        ("resolve_duplicate", json!({"groupID":OLD,"choiceID":NEW,"sessionID":MID}), "refused"),
        ("complete", json!({"sessionID":OLD}), "refused"),
    ] {
        let result = d.dispatch(&format!("moot_community_review_{suffix}"), &args, &unlock()).unwrap();
        assert_eq!(sc(result), json!({"outcome":outcome,"reason":"daemon-blocked"}));
    }
}

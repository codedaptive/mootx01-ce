//! CommunityDispatch's review routes: each tool reaches the coordinator.
//!
//! Integration group: the coordinator reads and writes review-state.json in a temporary layout directory.

use mootx01_cli::test_support::community::review::*;
use locus_kit::adjectives::AdjectiveSensitivity as Sensitivity;
use std::sync::Arc;
use serde_json::json;

#[test]
fn review_dispatch_routes_each_tool_to_the_coordinator() {
    let mut drawers = pair(false, Sensitivity::Normal);
    drawers.push(drawer(MID, NOW - 3598000, "Travel plans", "Travel notes", Sensitivity::Normal, false));
    let f = Fixture::new(drawers);
    let d = dispatch().with_review(Arc::new(f.coordinator));
    let u = unlock();

    let dashboard = sc(d.dispatch("moot_community_review_dashboard", &json!({}), &u).unwrap());
    assert_eq!(dashboard["modes"][0], json!({"kind":"morning","status":"due"}));

    let result = sc(d.dispatch("moot_community_review_session", &json!({"kind":"morning"}), &u).unwrap());
    assert_eq!(result["outcome"], "session");
    let session = &result["session"];
    let session_id = session["id"].as_str().unwrap();
    let action_id = session["actions"][0]["id"].as_str().unwrap();
    let action_args = json!({"actionID":action_id.to_uppercase(),"sessionID":session_id.to_uppercase()});
    assert_eq!(sc(d.dispatch("moot_community_review_apply", &action_args, &u).unwrap()), json!({"outcome":"applied"}));
    assert_eq!(sc(d.dispatch("moot_community_review_reverse", &action_args, &u).unwrap()), json!({"outcome":"applied"}));
    assert_eq!(sc(d.dispatch("moot_community_review_apply", &action_args, &u).unwrap()), json!({"outcome":"applied"}));

    let group = &session["duplicateGroups"][0];
    let duplicate_args = json!({"groupID":group["id"],"choiceID":group["choices"][0]["id"],"sessionID":session_id});
    assert_eq!(sc(d.dispatch("moot_community_review_resolve_duplicate", &duplicate_args, &u).unwrap()), json!({"outcome":"applied"}));
    assert_eq!(f.estate.calls.lock().unwrap().len(), 1);

    let completion = sc(d.dispatch("moot_community_review_complete", &json!({"sessionID":session_id}), &u).unwrap());
    assert_eq!(completion["outcome"], "completed");
    assert_eq!(completion["receipt"]["sessionID"], session_id);
    let dashboard = sc(d.dispatch("moot_community_review_dashboard", &json!({}), &u).unwrap());
    assert_eq!(dashboard["modes"][0]["kind"], "morning");
    assert_eq!(dashboard["modes"][0]["status"], "completed");
}

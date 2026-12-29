// codechi:test rit
//! The contradiction hunt and proposal: selection, frozen refusal and foreign
//! estates.

use std::sync::Arc;

use aria_mcp::estate_posture::EstatePosture;

use crate::dispatch_support::{v2_dispatcher, MonitoringProbe};

use super::contradictions_support::call;

#[test]
fn v2_contradiction_hunt_is_selected_and_proposal_is_a_frozen_write() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let hunt = call(&dispatcher, "moot_hunt_contradictions", serde_json::json!({"limit": 1}));
    assert_eq!(hunt["result"]["isError"], false, "{hunt}");
    let data = &hunt["result"]["structuredContent"]["data"];
    assert!(data["analysis_ref"].is_string());
    assert!(data["expires_at"].is_string());
    assert!(data["candidates"].as_array().is_some());
    assert!(data["candidates"].as_array().unwrap().iter().all(|candidate| {
        candidate.as_object().is_some_and(|object| {
            object.len() == 4
                && candidate["candidate_id"].is_string()
                && candidate["reason"].is_string()
                && candidate["source"].is_object()
                && candidate["target"].is_object()
        })
    }));

    let frozen = v2_dispatcher(Arc::new(MonitoringProbe::enabled()))
        .with_posture(EstatePosture::Frozen);
    let proposal = call(&frozen, "moot_propose_contradictions", serde_json::json!({
        "analysis_ref": "analysis_opaque", "candidate_ids": ["candidate_opaque"]
    }));
    assert_eq!(proposal["result"]["structuredContent"]["error"]["code"], "estate_frozen");
}

#[test]
fn hunt_contradictions_foreign_estate_is_invalid_argument() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let response = call(&dispatcher, "moot_hunt_contradictions", serde_json::json!({
        "estate_id": "abcdefab-cdef-abcd-efab-cdefabcdefab"
    }));
    assert_eq!(response["result"]["isError"], true, "{response}");
    assert_eq!(response["result"]["structuredContent"]["error"], serde_json::json!({
        "code": "invalid_argument",
        "message": "The requested estate is not available to this caller.",
        "retryable": false
    }));
}

#[test]
fn propose_contradictions_foreign_estate_is_invalid_argument() {
    let dispatcher = v2_dispatcher(Arc::new(MonitoringProbe::enabled()));
    let hunt = call(&dispatcher, "moot_hunt_contradictions", serde_json::json!({}));
    let existing_reference = hunt["result"]["structuredContent"]["data"]["analysis_ref"]
        .as_str().expect("a real hunt issues a reference");
    for reference in ["analysis_missing", existing_reference] {
        let response = call(&dispatcher, "moot_propose_contradictions", serde_json::json!({
            "estate_id": "abcdefab-cdef-abcd-efab-cdefabcdefab",
            "analysis_ref": reference, "candidate_ids": ["candidate_missing"]
        }));
        assert_eq!(response["result"]["isError"], true, "{response}");
        assert_eq!(response["result"]["structuredContent"]["error"], serde_json::json!({
            "code": "invalid_argument",
            "message": "The requested estate is not available to this caller.",
            "retryable": false
        }), "analysis_ref: {reference}");
    }
    let missing = call(&dispatcher, "moot_propose_contradictions", serde_json::json!({
        "analysis_ref": "analysis_missing", "candidate_ids": ["candidate_missing"]
    }));
    assert_eq!(missing["result"]["structuredContent"]["error"]["code"], "proposal_expired");
}

// codechi:test rit
//! Pins the selected-v2 `moot_memory_get` eligibility rule for absorbed
//! constituents. Rust twin of `AriaV2MemoryGetEligibilityTests` (Swift).
//!
//! A constituent absorbed into a vague parent carries LocusKit bit 21
//! (`represented_by_vague`) and sits outside the default recall tier. The get
//! path names no tier, so the default applies and an absorbed constituent must
//! refuse exactly as a nonexistent id does. A distinct sibling filed alongside
//! the cluster must still be returned, so the refusal cannot be explained by an
//! empty or broken estate.
//!
//! Absorption is driven through LocusKit's public `Estate::consolidate_transactionally`,
//! the primitive the consolidation sweep ends with, rather than through
//! `consolidation_sweep_report`. The sweep takes `now_ms` in epoch milliseconds
//! (R-309) and compares a drawer's millisecond `filed_at` against a millisecond
//! age cutoff (`minimum_age_seconds`, 90 days by default), so a drawer captured on
//! a real clock is no sweep candidate until it is that old. The Swift twin runs the
//! sweep itself.

use std::collections::BTreeMap;

use crate::test_support;
use test_support::SelectedV2Session;

use aria_mcp::estate_registry::EstateRegistry;
use serving_lib::JsonValue;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::DrawerFeatureFlags;

const CLUSTER_BODIES: [&str; 4] = [
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist now.",
    "Project Falcon deadline moved to March again. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target remains the staging cluster. Maria owns the Falcon rollout checklist.",
];
const DISTINCT_SIBLING: &str =
    "The telescope needs a new focuser knob. Jupiter rises after midnight this week. Collimation drifts in cold air.";
const NONEXISTENT_ID: &str = "00000000-0000-4000-8000-000000000000";
/// Stands in for the consolidation output. It carries `IS_VAGUE` and no
/// constituent body, so the default tier admits it and nothing in this test
/// depends on its content.
const VAGUE_PARENT_ID: &str = "7d3f1e2a-9c4b-4e8a-8f10-2b6d5c9a1e47";
const VAGUE_PARENT_BODY: &str =
    "Project Falcon: deadline moved to March; staging cluster; Maria owns the rollout checklist.";
const CONSOLIDATION_AUTHOR: &str = "aria-mcp-get-eligibility-test";

macro_rules! args {
    () => { BTreeMap::new() };
    ( $( $k:expr => $v:expr ),+ $(,)? ) => {{
        let mut m = BTreeMap::new();
        $( m.insert($k.to_string(), JsonValue::try_from(serde_json::json!($v)).unwrap()); )+
        m
    }};
}

fn is_success(result: &serde_json::Value) -> bool {
    result["isError"] == serde_json::json!(false)
}

fn is_tool_error(result: &serde_json::Value) -> bool {
    result["isError"] == serde_json::json!(true)
}

/// Files one memory through the selected v2 surface and returns its id.
fn file_memory(session: &SelectedV2Session, content: &str) -> String {
    let subject: String = content.chars().take(120).collect();
    let result = session
        .call(
            "moot_file_memory",
            &args![
                "content" => content,
                "subject" => subject.as_str(),
                "location" => "lab",
                "impatient" => true
            ],
        )
        .expect("selected-v2 file_memory must succeed");
    assert!(is_success(&result), "file_memory should succeed; got: {result:?}");
    result["structuredContent"]["data"]["memory_id"]
        .as_str()
        .expect("file_memory must return structured memory_id")
        .to_owned()
}

#[test]
fn absorbed_constituent_get_refuses_like_nonexistent_and_sibling_still_returned() {
    let session = SelectedV2Session::new(EstateRegistry::new_inmemory_bare());

    let cluster: Vec<String> = CLUSTER_BODIES
        .iter()
        .map(|body| file_memory(&session, body))
        .collect();
    let sibling_id = file_memory(&session, DISTINCT_SIBLING);

    let ids: Vec<&str> = cluster.iter().map(String::as_str).collect();
    {
        let coord = session.coord.lock().expect("coordinator lock");
        let estate = coord
            .estate_for(&session.default.handle)
            .expect("default estate is open");
        let constituents = estate.get_drawers(&ids).expect("constituents load");
        assert_eq!(constituents.len(), ids.len(), "every cluster drawer was captured");
        let first = &constituents[0];
        let mut vague = Drawer::new(
            VAGUE_PARENT_ID,
            VAGUE_PARENT_BODY,
            first.parent_node_id.clone(),
            CONSOLIDATION_AUTHOR,
            first.filed_at,
            first.embedding_model_id.clone(),
        );
        vague.operational_bitmap = DrawerFeatureFlags::IS_VAGUE;
        estate
            .consolidate_transactionally(&vague, &ids, CONSOLIDATION_AUTHOR, first.filed_at)
            .expect("consolidation absorbs the cluster into the vague parent");

        // Precondition: the cluster rows carry bit 21. Without it the refusal
        // below would not be a test of absorption.
        let rows = estate.get_drawers(&ids).expect("constituents reload");
        assert!(
            rows.iter()
                .all(|d| d.operational_bitmap & DrawerFeatureFlags::REPRESENTED_BY_VAGUE != 0),
            "every cluster row carries bit 21"
        );
    }

    let missing = session
        .call("moot_memory_get", &args!["memory_id" => NONEXISTENT_ID])
        .expect("get returns a tool result");
    assert!(
        is_tool_error(&missing)
            && missing["structuredContent"]["error"]["code"] == serde_json::json!("memory_not_found"),
        "nonexistent id must refuse with memory_not_found; got: {missing:?}"
    );
    let missing_error = missing["structuredContent"]["error"].clone();

    for id in &ids {
        let result = session
            .call("moot_memory_get", &args!["memory_id" => *id])
            .expect("get returns a tool result");
        assert!(
            is_tool_error(&result),
            "absorbed constituent {id} must refuse; got: {result:?}"
        );
        assert_eq!(
            result["structuredContent"]["error"], missing_error,
            "absorbed constituent {id} must refuse with the nonexistent-id refusal"
        );
    }

    let sibling = session
        .call("moot_memory_get", &args!["memory_id" => sibling_id.as_str()])
        .expect("get returns a tool result");
    assert!(
        is_success(&sibling),
        "the distinct sibling must still be returned; got: {sibling:?}"
    );
    let returned: Vec<&str> = sibling["structuredContent"]["data"]["memories"]
        .as_array()
        .expect("get success carries a memories array")
        .iter()
        .filter_map(|memory| memory["memory_id"].as_str())
        .collect();
    assert_eq!(returned, vec![sibling_id.as_str()]);
}

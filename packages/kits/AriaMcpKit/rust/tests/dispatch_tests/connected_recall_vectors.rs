// codechi:test rit
//! moot_recall_connected against the shared cross-port vector and an anchor outside the wing.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success};
use super::support::{file_one_memory_v2_with_exportability, selected_result_ids};

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

/// Asserts the shared v2 connected-recall vector (Tests/Conformance JSON, read by
/// both ports). Keeping the two assertions in one vector makes either regression
/// observable: a wing
/// incorrectly applied to anchors loses the control anchor, while raw drawer
/// projection retains the filtered graph endpoint in the selected result set.
#[test]
fn connected_recall_matches_shared_cross_port_vector() {
    use locus_kit::frames::TunnelCaptureFrame;
    use std::{fs, path::Path};

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    let path = Path::new(&manifest_dir)
        .parent()
        .expect("rust manifest must sit beneath AriaMcpKit")
        .join("Tests/Conformance/aria_v2_connected_recall_parity_vector.json");
    let vector: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read shared connected-recall vector at {}: {error}", path.display())),
    )
    .expect("shared connected-recall vector must be valid JSON");
    let vector = &vector["vector"];
    let anchor_spec = &vector["anchor"];
    let target_spec = &vector["target"];
    let string = |object: &serde_json::Value, key: &str| {
        object[key]
            .as_str()
            .unwrap_or_else(|| panic!("shared vector missing string {key}"))
            .to_owned()
    };
    let expected = &vector["expected"];
    let anchor_content = string(anchor_spec, "content");
    let anchor_location = string(anchor_spec, "location");
    let target_content = string(target_spec, "content");
    let target_location = string(target_spec, "location");
    let tunnel_wing = string(vector, "tunnel_wing");
    let query = string(vector, "query");
    let control_filter = string(vector, "control_filter");
    let filtered_filter = string(vector, "filtered_filter");

    let registry = EstateRegistry::new_inmemory_bare();
    let session = SelectedV2Session::new(registry);
    let anchor = file_one_memory_v2_with_exportability(
        &session,
        &anchor_content,
        &anchor_location,
        anchor_spec["exportability"].as_str(),
    );
    let target = file_one_memory_v2_with_exportability(
        &session,
        &target_content,
        &target_location,
        target_spec["exportability"].as_str(),
    );
    {
        let coord = session.coord.lock().unwrap();
        let estate = coord.estate_for(&session.default.handle).expect("estate must be open");
        let mut tunnel = TunnelCaptureFrame::new(
            &tunnel_wing, &tunnel_wing, &tunnel_wing, &tunnel_wing,
            "shared v2 connected-recall parity tunnel", "test",
        );
        tunnel.source_drawer_id = Some(target.clone());
        tunnel.target_drawer_id = Some(anchor.clone());
        estate.capture_tunnel(tunnel, aria_mcp::dispatch::wall_now())
            .expect("shared-vector tunnel capture must succeed");
    }
    let expected_ids = |field: &str| -> std::collections::BTreeSet<String> {
        expected[field]
            .as_array()
            .unwrap_or_else(|| panic!("shared vector missing expected {field} keys"))
            .iter()
            .map(|key| match key.as_str() {
                Some("anchor") => anchor.clone(),
                Some("target") => target.clone(),
                _ => panic!("shared vector has unknown result key {key}"),
            })
            .collect()
    };

    let call = |filter: &str| session.call(
        "moot_recall_connected",
        &args![
            "query" => query.as_str(),
            "wing" => tunnel_wing.as_str(),
            "filter" => filter,
            "limit" => vector["limit"].as_i64().expect("shared vector limit")
        ],
    ).expect("shared-vector connected recall must dispatch");
    let control = call(&control_filter);
    assert!(is_success(&control), "shared-vector control must succeed: {control:?}");
    let control_ids: std::collections::BTreeSet<String> = selected_result_ids(&control)
        .into_iter().map(str::to_owned).collect();
    assert_eq!(control_ids, expected_ids("control_result_keys"),
        "wing must not scope anchor recall and control must prove tunnel reachability");

    let filtered = call(&filtered_filter);
    assert!(is_success(&filtered), "shared-vector filtered recall must succeed: {filtered:?}");
    let filtered_ids: std::collections::BTreeSet<String> = selected_result_ids(&filtered)
        .into_iter().map(str::to_owned).collect();
    assert_eq!(filtered_ids, expected_ids("filtered_result_keys"),
        "caller-filtered full hydration must omit the graph endpoint from selected v2 results");
}

/// Wing scopes the tunnel lookup only, never the anchor search.
/// A tunnel-less anchor outside the request wing must still appear in the control result.
#[test]
fn connected_recall_anchor_outside_request_wing_without_tunnel() {
    use std::{fs, path::Path};

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("CARGO_MANIFEST_DIR must be set during cargo test");
    let path = Path::new(&manifest_dir)
        .parent()
        .expect("rust manifest must sit beneath AriaMcpKit")
        .join("Tests/Conformance/aria_v2_connected_recall_parity_vector.json");
    let doc: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read shared connected-recall vector at {}: {error}", path.display())),
    )
    .expect("shared connected-recall vector must be valid JSON");
    let vec = &doc["anchor_wing_independence_vector"];
    let anchor_spec = &vec["anchor"];
    let string = |object: &serde_json::Value, key: &str| {
        object[key]
            .as_str()
            .unwrap_or_else(|| panic!("anchor-wing vector missing string {key}"))
            .to_owned()
    };
    let anchor_content = string(anchor_spec, "content");
    let anchor_location = string(anchor_spec, "location");
    let request_wing = string(vec, "request_wing");
    let query = string(vec, "query");
    let control_filter = string(vec, "control_filter");
    let limit = vec["limit"].as_i64().expect("anchor-wing vector limit");

    let registry = EstateRegistry::new_inmemory_bare();
    let session = SelectedV2Session::new(registry);
    // File the anchor in its own room; capture no tunnel so nothing bridges it into the request wing.
    let anchor = file_one_memory_v2_with_exportability(
        &session,
        &anchor_content,
        &anchor_location,
        anchor_spec["exportability"].as_str(),
    );

    // Derive the expected set from the fixture so a change to expected.control_result_keys is caught.
    let expected = &vec["expected"];
    let expected_ids = |field: &str| -> std::collections::BTreeSet<String> {
        expected[field]
            .as_array()
            .unwrap_or_else(|| panic!("anchor-wing vector missing expected {field} keys"))
            .iter()
            .map(|key| match key.as_str() {
                Some("anchor") => anchor.clone(),
                _ => panic!("anchor-wing vector has unknown result key {key}"),
            })
            .collect()
    };

    let control = session.call(
        "moot_recall_connected",
        &args![
            "query" => query.as_str(),
            "wing" => request_wing.as_str(),
            "filter" => control_filter.as_str(),
            "limit" => limit
        ],
    ).expect("anchor-wing connected recall must dispatch");
    assert!(is_success(&control), "anchor-wing control must succeed: {control:?}");
    let control_ids: std::collections::BTreeSet<String> = selected_result_ids(&control)
        .into_iter().map(str::to_owned).collect();
    assert_eq!(control_ids, expected_ids("control_result_keys"),
        "folding the request wing into the anchor filter would exclude the tunnel-less anchor; got IDs: {control_ids:?}");
}

// codechi:test rit
//! Tunnel lifecycle: proposed, withdrawn and superseded tunnels stay out of
//! connection_search, connection_map and the memory_get linked summary.

use std::collections::BTreeMap;

use crate::test_support::SelectedV2Session;
use crate::dispatch_support::{args, is_success, selected_data};
use super::support::file_one_memory_v2;

use aria_mcp::{
    estate_registry::EstateRegistry,
};
use serving_lib::JsonValue;

// ---------------------------------------------------------------------------
// 5b. Lifecycle enforcement — proposed/withdrawn/superseded tunnels must not
//     leak through moot_connection_search or moot_connection_map.
// ---------------------------------------------------------------------------

fn insert_lifecycle_tunnel_for_session(
    session: &SelectedV2Session,
    src_drawer_id: &str,
    tgt_drawer_id: &str,
    lifecycle: locus_kit::tunnel_operational::TunnelLifecycle,
) {
    use locus_kit::tunnel::Tunnel;
    let now = aria_mcp::dispatch::wall_now();
    let (src_wing, src_room) = {
        let coord = session.coord.lock().unwrap();
        let mut frame = locus_kit::filter::RecallFrame::new(vec![]);
        frame.limit = Some(256);
        let all = coord
            .recall(&session.default.handle, frame, now)
            .expect("recall for wing resolution must succeed");
        let source = all.iter().find(|d| d.id == src_drawer_id)
            .unwrap_or_else(|| panic!("src_drawer_id {src_drawer_id} not found — file a memory first"));
        let node_names = coord.try_resolve_drawer_node_names(
            &session.default.handle,
            &[source.parent_node_id.clone()],
        ).expect("resolve node names");
        node_names
            .get(&source.parent_node_id)
            .cloned()
            .unwrap_or_else(|| ("unknown-wing".to_string(), "unknown-room".to_string()))
    };
    let t = Tunnel {
        id: format!("lc-test-{src_drawer_id}-{}", lifecycle.raw_value()),
        source_wing: src_wing,
        source_room: src_room,
        source_drawer_id: Some(src_drawer_id.to_string()),
        target_wing: "tgt".to_string(),
        target_room: "r2".to_string(),
        target_drawer_id: Some(tgt_drawer_id.to_string()),
        label: "lifecycle-test-edge".to_string(),
        kind: locus_kit::tunnel_operational::TunnelKind::References,
        adjective_bitmap: 0,
        operational_bitmap: (lifecycle.raw_value()) << 3,
        provenance_bitmap: 0,
        added_by: "test".to_string(),
        filed_at: now,
        tombstoned_at: None,
        removed_by_batch: None,
        order_key: None,
        ext: None,
    };
    session.default.store.add_tunnel(&t).expect("add_tunnel must succeed");
}

#[test]
fn connection_search_excludes_proposed_tunnels() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let src_id = file_one_memory_v2(&session, "lifecycle-cs-proposed-src", "lc/cs/proposed");
    let tgt_id = "dummy-tgt-proposed-cs";
    insert_lifecycle_tunnel_for_session(&session, &src_id, tgt_id, locus_kit::tunnel_operational::TunnelLifecycle::Proposed);

    let result = session.call(
        "moot_connection_search",
        &args!["memory_id" => src_id.as_str()],
    )
    .expect("connection_search must not throw");
    assert!(is_success(&result));
    assert!(selected_data(&result)["edges"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn connection_search_excludes_withdrawn_tunnels() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let src_id = file_one_memory_v2(&session, "lifecycle-cs-withdrawn-src", "lc/cs/withdrawn");
    let tgt_id = "dummy-tgt-withdrawn-cs";
    insert_lifecycle_tunnel_for_session(&session, &src_id, tgt_id, locus_kit::tunnel_operational::TunnelLifecycle::Withdrawn);

    let result = session.call(
        "moot_connection_search",
        &args!["memory_id" => src_id.as_str()],
    )
    .expect("connection_search must not throw");
    assert!(is_success(&result));
    assert!(selected_data(&result)["edges"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn connection_search_excludes_superseded_tunnels() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let src_id = file_one_memory_v2(&session, "lifecycle-cs-superseded-src", "lc/cs/superseded");
    let tgt_id = "dummy-tgt-superseded-cs";
    insert_lifecycle_tunnel_for_session(&session, &src_id, tgt_id, locus_kit::tunnel_operational::TunnelLifecycle::Superseded);

    let result = session.call(
        "moot_connection_search",
        &args!["memory_id" => src_id.as_str()],
    )
    .expect("connection_search must not throw");
    assert!(is_success(&result));
    assert!(selected_data(&result)["edges"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn connection_map_excludes_proposed_tunnels() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let src_id = file_one_memory_v2(&session, "lifecycle-cm-proposed-src", "lc/cm/proposed");
    let tgt_id = "dummy-tgt-proposed-cm";
    insert_lifecycle_tunnel_for_session(&session, &src_id, tgt_id, locus_kit::tunnel_operational::TunnelLifecycle::Proposed);

    let result = session.call(
        "moot_connection_map",
        &args!["memory_id" => src_id.as_str()],
    )
    .expect("connection_map must not throw");
    assert!(is_success(&result));
    assert!(selected_data(&result)["edges"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn connection_map_excludes_withdrawn_tunnels() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let src_id = file_one_memory_v2(&session, "lifecycle-cm-withdrawn-src", "lc/cm/withdrawn");
    let tgt_id = "dummy-tgt-withdrawn-cm";
    insert_lifecycle_tunnel_for_session(&session, &src_id, tgt_id, locus_kit::tunnel_operational::TunnelLifecycle::Withdrawn);

    let result = session.call(
        "moot_connection_map",
        &args!["memory_id" => src_id.as_str()],
    )
    .expect("connection_map must not throw");
    assert!(is_success(&result));
    assert!(selected_data(&result)["edges"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn connection_search_returns_active_and_excludes_proposed_same_source() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let src_id = file_one_memory_v2(&session, "lifecycle-cs-mixed-src", "lc/cs/mixed");
    let tgt_active = file_one_memory_v2(&session, "lifecycle-cs-mixed-tgt-active", "lc/cs/mixed-tgt");
    let tgt_proposed = "dummy-tgt-proposed-mixed";

    // Create one active tunnel via the MCP link verb (lifecycle = active by default).
    session.call(
        "moot_link_memories",
        &args!["from_id" => src_id.as_str(), "to_id" => tgt_active.as_str(), "relationship" => "references"],
    )
    .expect("moot_link_memories must succeed");

    // Insert one proposed tunnel directly with the same source drawer.
    insert_lifecycle_tunnel_for_session(&session, &src_id, tgt_proposed, locus_kit::tunnel_operational::TunnelLifecycle::Proposed);

    let result = session.call(
        "moot_connection_search",
        &args!["memory_id" => src_id.as_str()],
    )
    .expect("connection_search must not throw");
    assert!(is_success(&result));
    let edges = selected_data(&result)["edges"].as_array().expect("edges array");
    assert_eq!(edges.len(), 1, "exactly one active tunnel must appear");
    assert_eq!(edges[0]["to_id"], tgt_active);
}

// 5c. Lifecycle enforcement — memory_get must not surface proposed/withdrawn/
//     superseded tunnels in its linked-tunnel summary.

#[test]
fn memory_get_excludes_proposed_tunnels_from_linked_summary() {
    // Capture a real drawer, insert a proposed lifecycle tunnel pointing from it,
    // then assert memory_get reports "tunnels: 0" — the proposed edge is hidden.
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let src_id = file_one_memory_v2(&session, "find4-mg-proposed-src", "lc/mg/proposed");
    let tgt_id = "dummy-tgt-proposed-mg";
    insert_lifecycle_tunnel_for_session(
        &session, &src_id, tgt_id, locus_kit::tunnel_operational::TunnelLifecycle::Proposed,
    );

    let result = session.call(
        "moot_memory_get",
        &args!["memory_id" => src_id.as_str()],
    )
    .expect("memory_get must not throw for a real drawer");
    assert!(is_success(&result));
    assert!(selected_data(&result)["memories"][0]["tunnels"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn memory_get_excludes_withdrawn_tunnels_from_linked_summary() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let src_id = file_one_memory_v2(&session, "find4-mg-withdrawn-src", "lc/mg/withdrawn");
    let tgt_id = "dummy-tgt-withdrawn-mg";
    insert_lifecycle_tunnel_for_session(
        &session, &src_id, tgt_id, locus_kit::tunnel_operational::TunnelLifecycle::Withdrawn,
    );

    let result = session.call(
        "moot_memory_get",
        &args!["memory_id" => src_id.as_str()],
    )
    .expect("memory_get must not throw for a real drawer");
    assert!(is_success(&result));
    assert!(selected_data(&result)["memories"][0]["tunnels"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn memory_get_excludes_superseded_tunnels_from_linked_summary() {
    let registry = EstateRegistry::new_inmemory();
    let session = SelectedV2Session::new(registry);
    let src_id = file_one_memory_v2(&session, "find4-mg-superseded-src", "lc/mg/superseded");
    let tgt_id = "dummy-tgt-superseded-mg";
    insert_lifecycle_tunnel_for_session(
        &session, &src_id, tgt_id, locus_kit::tunnel_operational::TunnelLifecycle::Superseded,
    );

    let result = session.call(
        "moot_memory_get",
        &args!["memory_id" => src_id.as_str()],
    )
    .expect("memory_get must not throw for a real drawer");
    assert!(is_success(&result));
    assert!(selected_data(&result)["memories"][0]["tunnels"].as_array().is_some_and(Vec::is_empty));
}

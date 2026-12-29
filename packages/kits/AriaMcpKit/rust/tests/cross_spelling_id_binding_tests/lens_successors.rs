// codechi:test rit
//! The successors lens resolves and hydrates cross-spelled anchors and targets.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use locus_kit::tunnel_operational::TunnelLifecycle;
use persistence_kit::types::TypedValue;

use super::support::*;

#[test]
fn lens_successors_resolves_an_anchor_and_link_stored_in_the_other_ports_spelling() {
    let session = session();
    let seed = file_seed(&session);
    let a = plant_swift_drawer(&session, &seed, A, "successor anchor");
    let b = plant_swift_drawer(&session, &seed, B, "successor target");
    let link = session.call("moot_link_memories", &args!["from_id" => A, "to_id" => B, "relationship" => "references"])
        .expect("link dispatch");
    assert!(is_success(&link), "link succeeds: {link}");
    let edge = session.default.store.all_tunnels().expect("tunnels").into_iter()
        .find(|edge|edge.source_drawer_id.as_deref()==Some(a.as_str()) && edge.target_drawer_id.as_deref()==Some(b.as_str())).expect("stored link");
    let result = session.call("moot_lens_successors", &args!["wing" => edge.source_wing, "anchor_memory_id" => A])
        .expect("successors dispatch");
    assert!(is_success(&result), "successors must succeed: {result}");
    let row = named_row(data(&result)["successors"].as_array().expect("successors"), "id", B);
    assert_eq!(row["weight"], 1, "the existing recipe counts one link: {result}");
}

#[test]
fn lens_successors_hydrates_a_cross_spelled_target_with_a_window() {
    let session = session();
    let seed = file_seed(&session);
    let a = plant_swift_drawer(&session, &seed, A, "successor anchor");
    plant_swift_drawer(&session, &seed, B, "successor target");
    plant_tunnel(&session, TUNNEL_1, Some(&a), Some(B), "references", TunnelLifecycle::Active);
    let result = session.call("moot_lens_successors", &args!["wing" => "Lab", "anchor_memory_id" => a,
        "start_date" => "2020-01-01T00:00:00Z", "end_date" => "2100-01-01T00:00:00Z"]).expect("successors dispatch");
    assert!(is_success(&result), "successors must succeed: {result}");
    let row = named_row(data(&result)["successors"].as_array().expect("successors"), "id", B);
    assert!(row["eventTime"].is_string(), "target must hydrate: {result}");
}

#[test]
fn lens_successors_preserves_traversal_when_the_anchor_is_missing() {
    let session = session();
    let seed = file_seed(&session);
    let b = plant_swift_drawer(&session, &seed, B, "orphan edge target");
    plant_tunnel(&session, TUNNEL_1, Some(MISSING), Some(&b), "references", TunnelLifecycle::Active);
    let result = session.call("moot_lens_successors", &args!["wing" => "Lab", "anchor_memory_id" => MISSING]).expect("successors dispatch");
    assert!(is_success(&result), "missing anchor keeps recipe semantics: {result}");
    assert_eq!(data(&result)["successors"].as_array().expect("successors").len(), 1);
}

#[test]
fn lens_successors_refuses_an_unreadable_anchor() {
    let session = session();
    let seed = file_seed(&session);
    let a = plant_swift_drawer(&session, &seed, A, "unreadable anchor");
    let b = plant_swift_drawer(&session, &seed, B, "successor target");
    plant_tunnel(&session, TUNNEL_1, Some(&a), Some(&b), "references", TunnelLifecycle::Active);
    set_drawer_value(&session, &a, "lineageID", TypedValue::Text("not-a-lineage-uuid".to_owned()));
    assert!(session.default.store.get_drawer(&a).is_err());
    let result = session.call("moot_lens_successors", &args!["wing" => "Lab", "anchor_memory_id" => A]).expect("lens dispatch");
    assert_eq!(result["isError"], true, "a failed identity read keeps the lens refusal: {result}");
    assert_eq!(result["structuredContent"]["error"]["code"], "lens_unavailable");
    assert_eq!(result["structuredContent"]["error"]["message"], "The requested lens operation is unavailable in the selected estate.");
    assert_eq!(result["structuredContent"]["error"]["retryable"], false);
}

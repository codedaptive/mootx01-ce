// codechi:test rit
//! Connection reads follow edges whose endpoints are stored in the other
//! port's spelling.

use std::collections::BTreeMap;

use serving_lib::JsonValue;
use locus_kit::tunnel_operational::TunnelLifecycle;

use super::support::*;

#[test]
fn connection_search_finds_edges_stored_in_the_other_ports_spelling() {
    let session = session();
    let seed = file_seed(&session);
    let stored_a = plant_swift_drawer(&session, &seed, A, "search source");
    let stored_b = plant_swift_drawer(&session, &seed, B, "search target");
    plant_tunnel(&session, TUNNEL_1, Some(&stored_a), Some(&stored_b), "references", TunnelLifecycle::Active);

    let result = session
        .call("moot_connection_search", &args!["memory_id" => A, "direction" => "outgoing"])
        .expect("connection_search must dispatch");
    assert!(is_success(&result), "connection_search must succeed: {result}");
    let edges = data(&result)["edges"].as_array().expect("edges array");
    assert_eq!(edges.len(), 1, "the uppercase-endpoint edge must be found: {result}");
    assert_eq!(edges[0]["to_id"], B, "the wire prints canonical lowercase: {result}");
}

#[test]
fn connection_map_follows_edges_stored_in_the_other_ports_spelling() {
    let session = session();
    let seed = file_seed(&session);
    let stored_a = plant_swift_drawer(&session, &seed, A, "map first");
    let stored_b = plant_swift_drawer(&session, &seed, B, "map second");
    let stored_c = plant_swift_drawer(&session, &seed, C, "map third");
    plant_tunnel(&session, TUNNEL_1, Some(&stored_a), Some(&stored_b), "references", TunnelLifecycle::Active);
    plant_tunnel(&session, TUNNEL_2, Some(&stored_b), Some(&stored_c), "references", TunnelLifecycle::Active);

    let result = session
        .call("moot_connection_map", &args!["memory_id" => A, "depth" => 2])
        .expect("connection_map must dispatch");
    assert!(is_success(&result), "connection_map must succeed: {result}");
    let edges = data(&result)["edges"].as_array().expect("edges array");
    assert_eq!(edges.len(), 2, "both uppercase-endpoint edges must be followed: {result}");
}

#[test]
fn memory_get_full_returns_tunnels_stored_in_the_other_ports_spelling() {
    let session = session();
    let seed = file_seed(&session);
    let stored_a = plant_swift_drawer(&session, &seed, A, "get source");
    let stored_b = plant_swift_drawer(&session, &seed, B, "get target");
    // A mixed estate: the drawers are stored uppercase, the tunnel names them
    // in the lowercase spelling.
    let tunnel = plant_tunnel(&session, TUNNEL_1, Some(A), Some(B), "references", TunnelLifecycle::Active);
    assert_ne!(tunnel.source_drawer_id.as_deref(), Some(stored_a.as_str()), "fixture: source endpoint spelled unlike A");
    assert_ne!(tunnel.target_drawer_id.as_deref(), Some(stored_b.as_str()), "fixture: target endpoint spelled unlike B");

    let result = session
        .call("moot_memory_get", &args!["memory_id" => A, "depth" => "full"])
        .expect("memory_get must dispatch");
    assert!(is_success(&result), "memory_get must succeed: {result}");
    let memories = data(&result)["memories"].as_array().expect("memories array");
    assert_eq!(memories.len(), 1, "the Swift-spelled drawer must be returned: {result}");
    let tunnels = memories[0]["tunnels"].as_array().expect("tunnels array at depth full");
    assert_eq!(tunnels.len(), 1, "the uppercase-endpoint tunnel must be listed: {result}");
    assert_eq!(tunnels[0]["tunnel_id"], TUNNEL_1, "tunnel id on the wire: {result}");
    assert_eq!(tunnels[0]["far_endpoint_id"], B, "the wire prints canonical lowercase: {result}");
}

#[test]
fn connection_search_shows_an_edge_whose_endpoint_is_spelled_unlike_its_memory() {
    let session = session();
    let seed = file_seed(&session);
    let stored_a = plant_swift_drawer(&session, &seed, A, "mixed source");
    let stored_b = plant_swift_drawer(&session, &seed, B, "mixed target");
    // A mixed estate: the drawers are stored uppercase, the tunnel names them
    // in the lowercase spelling, so each endpoint read must match across case.
    let tunnel = plant_tunnel(&session, TUNNEL_1, Some(A), Some(B), "references", TunnelLifecycle::Active);
    assert_ne!(tunnel.source_drawer_id.as_deref(), Some(stored_a.as_str()), "fixture: source endpoint spelled unlike A");
    assert_ne!(tunnel.target_drawer_id.as_deref(), Some(stored_b.as_str()), "fixture: target endpoint spelled unlike B");

    let result = session
        .call("moot_connection_search", &args!["memory_id" => A, "direction" => "outgoing"])
        .expect("connection_search must dispatch");
    assert!(is_success(&result), "connection_search must succeed: {result}");
    let edges = data(&result)["edges"].as_array().expect("edges array");
    assert_eq!(edges.len(), 1, "the edge with lowercase endpoints must be shown: {result}");
    assert_eq!(edges[0]["to_id"], B, "the wire prints canonical lowercase: {result}");
}

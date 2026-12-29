// codechi:test rit
//! Fact search resolves fact sources and successor edges in every spelling,
//! without bypassing the live sensitivity ceiling.

use locus_kit::adjectives::{AdjectiveSensitivity, State};
use locus_kit::tunnel::Tunnel;
use locus_kit::tunnel_operational::{TunnelKind, TunnelLifecycle};

use super::support::*;

#[test]
fn fact_search_resolves_a_source_spelled_unlike_its_memory() {
    let session = session();
    let seed = file_seed(&session);
    let stored = plant_swift_drawer(&session, &seed, A, "fact source");
    plant_fact(&session, A);
    assert_ne!(A, stored, "fixture: fact source text differs from its stored drawer");

    let result = fact_search(&session);
    let rows = data(&result)["facts"].as_array().expect("facts array");
    assert_eq!(rows.len(), 1, "the fact's cross-spelled source must resolve: {result}");
    assert_eq!(rows[0]["source_memory_id"], A);
    assert_eq!(rows[0]["source_state"], "active");

    let drawer = stored_drawer(&session, &stored);
    set_source_bitmap(&session, &stored, (drawer.adjective_bitmap & !(63 << 6))
        | (AdjectiveSensitivity::Restricted.raw_value() << 6));
    let hidden = fact_search(&session);
    assert_eq!(data(&hidden)["facts"].as_array().expect("facts array").len(), 0,
        "resolving another spelling must not bypass the live source ceiling: {hidden}");
}

/// A superseded source whose successor edge can spell either endpoint unlike
/// its drawer. The fact itself names its source in the stored spelling, so
/// failure isolates the successor read rather than the fact-source gate.
fn fact_search_with_successor(source_endpoint: &str, target_endpoint: &str) -> serde_json::Value {
    let session = session();
    let seed = file_seed(&session);
    let stored_a = plant_swift_drawer(&session, &seed, A, "superseded fact source");
    let stored_b = plant_swift_drawer(&session, &seed, B, "visible successor");
    let source = stored_drawer(&session, &stored_a);
    set_source_bitmap(&session, &stored_a, (source.adjective_bitmap & !63) | State::Superseded.raw_value());
    assert_eq!(stored_drawer(&session, &stored_a).state(), State::Superseded);
    plant_fact(&session, &stored_a);
    let mut edge = Tunnel::new(
        TUNNEL_1.to_owned(), "Lab".to_owned(), "source".to_owned(),
        "Lab".to_owned(), "target".to_owned(), "supersedes".to_owned(),
        "test".to_owned(), 1_791_220_950_000,
    ).with_lifecycle(TunnelLifecycle::Active);
    edge.kind = TunnelKind::Supersedes;
    edge.source_drawer_id = Some(source_endpoint.to_owned());
    edge.target_drawer_id = Some(target_endpoint.to_owned());
    session.default.store.add_tunnel(&edge).expect("plant successor edge");

    let result = fact_search(&session);
    let rows = data(&result)["facts"].as_array().expect("facts array");
    assert_eq!(rows.len(), 1, "the visible predecessor fact must remain: {result}");
    assert_eq!(rows[0]["source_state"], "superseded");
    assert_eq!(rows[0]["source_superseded_by"], serde_json::json!([B]),
        "the successor must resolve across endpoint spellings: {result}");

    let successor = stored_drawer(&session, &stored_b);
    set_source_bitmap(&session, &stored_b, (successor.adjective_bitmap & !(63 << 6))
        | (AdjectiveSensitivity::Restricted.raw_value() << 6));
    let hidden = fact_search(&session);
    let hidden_rows = data(&hidden)["facts"].as_array().expect("facts array");
    assert_eq!(hidden_rows.len(), 1);
    assert_eq!(hidden_rows[0]["source_superseded_by"], serde_json::json!([]),
        "a cross-spelled successor above the live ceiling must not leak: {hidden}");
    result
}

#[test]
fn fact_search_projects_a_successor_spelled_unlike_its_memory() {
    fact_search_with_successor(B, &upper(A));
}

#[test]
fn fact_search_follows_a_successor_edge_spelled_unlike_its_source() {
    fact_search_with_successor(&upper(B), A);
}

#[test]
fn fact_successors_gate_the_referenced_copy_before_deduplicating() {
    let session = session();
    let seed = file_seed(&session);
    let a = plant_swift_drawer(&session, &seed, A, "fact predecessor");
    let b = plant_swift_drawer(&session, &seed, B, "fact successor");
    let source = stored_drawer(&session, &a);
    set_source_bitmap(&session, &a, (source.adjective_bitmap & !63) | State::Superseded.raw_value());
    plant_fact(&session, &a);
    plant_duplicate(&session, &b, B);
    let successor = stored_drawer(&session, &b);
    let mut edge = Tunnel::new(TUNNEL_1.to_owned(), "Lab".to_owned(), "source".to_owned(),
        "Lab".to_owned(), "target".to_owned(), "supersedes".to_owned(), "test".to_owned(), UPPER_EVENT)
        .with_lifecycle(TunnelLifecycle::Active);
    edge.kind = TunnelKind::Supersedes;
    edge.source_drawer_id = Some(b.clone());
    edge.target_drawer_id = Some(a);
    session.default.store.add_tunnel(&edge).expect("successor edge");
    assert!(edge.adjective_sensitivity().raw_value() <= AdjectiveSensitivity::Elevated.raw_value());
    set_source_bitmap(&session, &b, (successor.adjective_bitmap & !(63 << 6)) | (AdjectiveSensitivity::Restricted.raw_value() << 6));
    let result = fact_search(&session);
    assert_eq!(data(&result)["facts"][0]["source_superseded_by"], serde_json::json!([]),
        "a visible alternate copy cannot bypass the referenced copy's ceiling: {result}");
}

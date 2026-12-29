// codechi:test zit
use neuron_kit::topology_analysis::{
    graph_topology, TopologyDrawerInput, TopologyTunnelInput,
};

fn drawer(id: &str, sensitivity: Option<&str>, dead: bool) -> TopologyDrawerInput {
    TopologyDrawerInput {
        id: id.to_owned(),
        udc_code: String::new(),
        filed_at: 1_700_000_000,
        event_time: 1_700_000_000,
        tombstoned: dead,
        tombstoned_at: if dead { Some(1_700_000_001) } else { None },
        sensitivity: sensitivity.map(str::to_owned),
    }
}

fn tunnel() -> TopologyTunnelInput {
    TopologyTunnelInput {
        source_drawer_id: Some("a".to_owned()),
        target_drawer_id: Some("b".to_owned()),
        filed_at: 1_700_000_000,
        tombstoned_at: None,
        kind: None,
        lifecycle: None,
        strength: None,
        contested: false,
        retired: false,
        endorsed: false,
        sensitivity: None,
    }
}

#[test]
fn graph_topology_passes_tunnel_attributes_through() {
    let _guard = crate::serial::shared();
    let mut input = tunnel();
    input.kind = Some("derivesFrom".to_owned());
    input.lifecycle = Some("proposed".to_owned());
    input.strength = Some("loadBearing".to_owned());
    input.contested = true;
    input.retired = true;
    input.endorsed = true;
    input.sensitivity = Some("restricted".to_owned());

    let result = graph_topology(&[drawer("a", None, false), drawer("b", None, false)], &[input], &[], "test", 0.0);
    let edge = result.edges.iter().find(|edge| edge.edge_type == "tunnel").unwrap();
    assert_eq!(edge.kind.as_deref(), Some("derivesFrom"));
    assert_eq!(edge.lifecycle.as_deref(), Some("proposed"));
    assert_eq!(edge.strength.as_deref(), Some("loadBearing"));
    assert!(edge.contested);
    assert!(edge.retired);
    assert!(edge.endorsed);
    assert_eq!(edge.sensitivity.as_deref(), Some("restricted"));
}

#[test]
fn graph_topology_passes_default_tunnel_attributes_through() {
    let _guard = crate::serial::shared();
    let result = graph_topology(&[drawer("a", None, false), drawer("b", None, false)], &[tunnel()], &[], "test", 0.0);
    let edge = result.edges.iter().find(|edge| edge.edge_type == "tunnel").unwrap();
    assert_eq!(edge.kind, None);
    assert_eq!(edge.lifecycle, None);
    assert_eq!(edge.strength, None);
    assert!(!edge.contested);
    assert!(!edge.retired);
    assert!(!edge.endorsed);
    assert_eq!(edge.sensitivity, None);
}

#[test]
fn dead_tunnel_edge_carries_attributes() {
    let _guard = crate::serial::shared();
    let mut input = tunnel();
    input.tombstoned_at = Some(1_700_000_001);
    input.kind = Some("respondsTo".to_owned());
    input.lifecycle = Some("withdrawn".to_owned());
    input.strength = Some("weak".to_owned());
    input.sensitivity = Some("secret".to_owned());
    input.contested = true;
    input.retired = true;
    input.endorsed = true;

    let result = graph_topology(&[drawer("a", None, false), drawer("b", None, false)], &[input], &[], "test", 0.0);
    let edge = result.edges.iter().find(|edge| edge.edge_type == "tunnel").unwrap();
    assert_eq!(edge.kind.as_deref(), Some("respondsTo"));
    assert_eq!(edge.lifecycle.as_deref(), Some("withdrawn"));
    assert_eq!(edge.strength.as_deref(), Some("weak"));
    assert_eq!(edge.sensitivity.as_deref(), Some("secret"));
    assert!(edge.contested);
    assert!(edge.retired);
    assert!(edge.endorsed);
    assert!(edge.tombstoned_ts.is_some());
}

#[test]
fn drawer_nodes_carry_sensitivity() {
    let _guard = crate::serial::shared();
    let result = graph_topology(&[drawer("live", Some("elevated"), false), drawer("dead", Some("secret"), true), drawer("unspecified", None, false)], &[], &[], "test", 0.0);
    let live = result.nodes.iter().find(|node| node.id == "live").unwrap();
    let dead = result.nodes.iter().find(|node| node.id == "dead").unwrap();
    let unspecified = result.nodes.iter().find(|node| node.id == "unspecified").unwrap();
    assert_eq!(live.sensitivity.as_deref(), Some("elevated"));
    assert_eq!(dead.sensitivity.as_deref(), Some("secret"));
    assert_eq!(unspecified.sensitivity, None);
}

#[test]
fn two_tunnels_on_one_pair_give_two_edges() {
    let _guard = crate::serial::shared();
    let mut first = tunnel();
    first.kind = Some("references".to_owned());
    let mut second = tunnel();
    second.kind = Some("blocks".to_owned());
    let result = graph_topology(&[drawer("a", None, false), drawer("b", None, false)], &[first, second], &[], "test", 0.0);
    let mut kinds: Vec<&str> = result.edges.iter().filter(|edge| edge.edge_type == "tunnel").map(|edge| edge.kind.as_deref().unwrap()).collect();
    kinds.sort_unstable();
    assert_eq!(kinds, ["blocks", "references"]);
}

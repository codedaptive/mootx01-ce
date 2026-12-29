// codechi:test rit
//! Tests of the snapshot's drawer encodings, placement keys, fact counts and
//! the inputs token's drawer-placement and tree-node records.

use locus_kit::drawer::Drawer;
use locus_kit::kg_fact::KGFact;

use super::TopologyInputsToken;
use super::topology_fact_counts::topology_fact_counts;
use super::topology_snapshot_growth_tests::{drawer_row, node};
use super::topology_snapshot_node_json::topology_snapshot_node_json;

#[test]
fn drawer_nodes_carry_encodings_on_the_wire() {
    // Trust is adjective bits 18-23, state adjective bits 0-5, confidence
    // provenance bits 24-29.
    let trust = [(0, "verbatim"), (1, "observed"), (2, "imported"), (3, "canonical"), (4, "derived"), (5, "proposed"), (6, "ambient")];
    let state = [(0, "active"), (1, "pending"), (2, "contested"), (3, "accepted"), (16, "superseded"), (17, "decayed"), (18, "withdrawn"), (19, "expired"), (32, "rejected"), (33, "tombstoned")];
    let confidence = [(0, "null"), (16, "low"), (32, "medium"), (48, "high"), (56, "verified")];
    let rows = trust.iter().map(|&(raw, s)| ("trust", s, raw << 18, 0))
        .chain(state.iter().map(|&(raw, s)| ("state", s, raw, 0)))
        .chain(confidence.iter().map(|&(raw, s)| ("confidence", s, 0, raw << 24)));
    for (key, spelling, adjective_bitmap, provenance) in rows {
        let mut drawer = drawer_row();
        drawer.adjective_bitmap = adjective_bitmap;
        drawer.provenance = provenance;
        let json = topology_snapshot_node_json(&node(0, None), None, Some(&drawer), None, 0);
        assert_eq!(json[key], serde_json::json!(spelling), "{key} {spelling}");
    }
    let chest = ("room".to_owned(), Some("room/0".to_owned()));
    let direct = ("room".to_owned(), None);
    for (placement, fact_count, room, group) in [
        (Some(&chest), 3, Some("room"), Some("room/0")),
        (Some(&direct), 0, Some("room"), None),
        (None, 1, None, None),
    ] {
        let json = topology_snapshot_node_json(&node(0, None), None, None, placement, fact_count);
        assert_eq!(json["factCount"], serde_json::json!(fact_count));
        assert_eq!(json.get("roomId").and_then(|v| v.as_str()), room);
        assert_eq!(json.get("chestGroupId").and_then(|v| v.as_str()), group);
    }
}

#[test]
fn token_changes_when_any_containment_input_changes() {
    use genius_locus_kit::coordinator::{EstateNodeTree, EstateTreeNode, EstateTreeNodeKind};
    let fingerprint = |field: &str| {
        let mut drawer = drawer_row();
        let mut node = EstateTreeNode {
            id: "wing".into(), parent_id: "root".into(), depth: 1, kind: EstateTreeNodeKind::Wing,
            live_drawer_count: 1, is_hidden: false, display_name: Some("Alpha".into()), direct_drawers: None,
        };
        match field {
            "parent_node_id" => drawer.parent_node_id = "other".into(),
            "trust" => drawer.adjective_bitmap = 1 << 18,
            "state" => drawer.adjective_bitmap = 1,
            "confidence" => drawer.provenance = 16 << 24,
            "tree name" => node.display_name = Some("Beta".into()),
            "tree kind" => node.kind = EstateTreeNodeKind::Room,
            "tree parent" => node.parent_id = "other".into(),
            "tree count" => node.live_drawer_count = 2,
            "tree hidden" => node.is_hidden = true,
            _ => (),
        }
        TopologyInputsToken::new(&[drawer], &[], &[], &EstateNodeTree { root_id: "root".into(), nodes: vec![node] }).fingerprint()
    };
    for field in ["parent_node_id", "trust", "state", "confidence", "tree name", "tree kind", "tree parent", "tree count", "tree hidden"] {
        assert_ne!(fingerprint("base"), fingerprint(field), "{field}");
    }
    assert_eq!(fingerprint("base").split(':').nth(1), Some("lr1"));
}


#[test]
fn fact_counts_match_drawer_ids_lowercased() {
    let fact = |id: &str, source: &str| KGFact::new(id.into(), "s".into(), "r".into(), "o".into(), source.into(), 1_700_000_000);
    let drawers = [
        Drawer::new("ABC-Mixed", "content", "node", "test", 1_700_000_000, "model"),
        Drawer::new("other", "content", "node", "test", 1_700_000_000, "model"),
    ];
    let counts = topology_fact_counts(&drawers, &[fact("f1", "abc-mixed"), fact("f2", "ABC-MIXED"), fact("f3", "unrelated")]);
    for (id, expected) in [("ABC-Mixed", 2), ("other", 0)] {
        assert_eq!(counts.get(id).copied(), Some(expected), "{id}");
    }
}

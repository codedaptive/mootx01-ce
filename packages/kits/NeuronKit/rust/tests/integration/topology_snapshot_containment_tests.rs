//! Real estate and governor snapshots, including containment and privacy.
use locus_kit::adjectives::AdjectiveSensitivity::{Normal, Restricted, Secret};
use locus_kit::kg_fact::KGFact;
use serde_json::{json, Value};

use super::topology_snapshot_support::{Fixture, NOW};

fn node<'a>(snapshot: &'a Value, id: &str) -> &'a Value {
    snapshot["nodes"].as_array().unwrap().iter().find(|n| n["id"] == id).unwrap()
}

#[test]
fn topology_snapshot_containment() {
    let _guard = super::serial::shared();
    let mut f = Fixture::new();
    let direct = f.capture("Alpha", "First", "direct drawer", Normal);
    let chest = f.capture("Alpha", "Second", "chest drawer", Normal);
    let other = f.capture("Beta", "Third", "other drawer", Normal);
    f.coord.lock().unwrap().estate_for(&f.handle).unwrap().rebin_room("Alpha", "Second", (NOW * 1000) as i64).unwrap();
    let tree = f.coord.lock().unwrap().estate_node_tree(&f.handle).unwrap();
    let current = f.coord.lock().unwrap().get_drawers(&f.handle, &[&chest.id]).unwrap().remove(0);
    assert_ne!(current.parent_node_id, chest.parent_node_id, "fixture must place a drawer in a chest");
    let alpha = &tree.nodes[0];
    let beta = &tree.nodes[4];
    f.store.add_kg_fact(&KGFact::new("fact-one".into(), "subject".into(), "relation".into(), "object".into(), direct.id.clone(), (NOW * 1000) as i64)).unwrap();
    let snapshot = f.tick(0);
    assert_eq!(snapshot["topologyVersion"], 4);
    assert_eq!(snapshot["wings"], json!([
        {"id": alpha.id, "name": "Alpha", "liveDrawerCount": 2, "hidden": false},
        {"id": beta.id, "name": "Beta", "liveDrawerCount": 1, "hidden": false}
    ]));
    assert_eq!(snapshot["rooms"], json!([
        {"id": direct.parent_node_id, "wingId": alpha.id, "name": "First", "liveDrawerCount": 1, "hidden": false},
        {"id": chest.parent_node_id, "wingId": alpha.id, "name": "Second", "liveDrawerCount": 1, "hidden": false},
        {"id": other.parent_node_id, "wingId": beta.id, "name": "Third", "liveDrawerCount": 1, "hidden": false}
    ]));
    let group = format!("{}/0", chest.parent_node_id);
    assert_eq!(snapshot["chestGroups"], json!([{"id": group, "roomId": chest.parent_node_id, "liveDrawerCount": 1, "hidden": false}]));
    for (drawer, room, fact_count) in [(&direct, &direct.parent_node_id, 1), (&chest, &chest.parent_node_id, 0), (&other, &other.parent_node_id, 0)] {
        let n = node(&snapshot, &drawer.id);
        assert_eq!(n["roomId"], *room);
        assert_eq!(n["trust"], "verbatim");
        assert_eq!(n["state"], "active");
        assert_eq!(n["confidence"], "null");
        assert_eq!(n["factCount"], fact_count);
        if drawer.id == chest.id { assert_eq!(n["chestGroupId"], group); }
        else { assert!(n.get("chestGroupId").is_none()); }
    }
    f.tick(1);
    assert_eq!(f.writes.lock().unwrap().len(), 1, "unchanged estate must not write");
}

#[test]
fn topology_snapshot_tiers() {
    let _guard = super::serial::shared();
    let mut f = Fixture::new();
    let public = f.capture("Visible", "Public", "normal", Normal);
    let private = f.capture("Visible", "Private", "restricted", Restricted);
    let secret = f.capture("Secret wing", "Secret room", "secret", Secret);
    f.coord.lock().unwrap().estate_for(&f.handle).unwrap().rebin_room("Secret wing", "Secret room", (NOW * 1000) as i64).unwrap();
    let tree = f.coord.lock().unwrap().estate_node_tree(&f.handle).unwrap();
    let visible_wing = &tree.nodes.iter().find(|n| n.id == public.parent_node_id).unwrap().parent_id;
    let secret_wing = &tree.nodes.iter().find(|n| n.id == secret.parent_node_id).unwrap().parent_id;
    let snapshot = f.tick(0);
    for (kind, id, hidden, name) in [
        ("wings", visible_wing.as_str(), false, Some("Visible")),
        ("wings", secret_wing.as_str(), true, None),
        ("rooms", public.parent_node_id.as_str(), false, Some("Public")),
        ("rooms", private.parent_node_id.as_str(), true, None),
        ("rooms", secret.parent_node_id.as_str(), true, None),
    ] {
        let value = snapshot[kind].as_array().unwrap().iter().find(|v| v["id"] == id).unwrap();
        assert_eq!(value["hidden"], hidden, "{kind} {id}");
        assert_eq!(value.get("name").and_then(Value::as_str), name, "{kind} {id}");
        if hidden { assert!(value.get("name").is_none(), "{kind} {id}"); }
    }
    let groups = snapshot["chestGroups"].as_array().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["hidden"], true);
    for group in groups { assert!(group.get("name").is_none()); }
}

#[test]
fn topology_snapshot_room_move_recomputes() {
    let _guard = super::serial::shared();
    let mut f = Fixture::new();
    let moving = f.capture("Wing", "First", "moving", Normal);
    let destination = f.capture("Wing", "Second", "destination", Normal);
    let before = f.tick(0);
    assert_eq!(f.writes.lock().unwrap().len(), 1);
    f.coord.lock().unwrap().reanchor_at(&f.handle, &moving.id, Some("Second"), None, None, (NOW * 1000) as i64).unwrap();
    let after = f.tick(2);
    assert_eq!(f.writes.lock().unwrap().len(), 2, "moving rooms must write a new snapshot");
    assert_eq!(node(&before, &moving.id)["roomId"], moving.parent_node_id);
    assert_eq!(node(&after, &moving.id)["roomId"], destination.parent_node_id);
}

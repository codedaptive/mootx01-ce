// codechi:test rit
//! Twin of Swift `TopologyContainmentTests`.

use locus_kit::drawer::Drawer;
use serde_json::json;

use super::TopologyContainment;
use super::super::topology_test_fixtures::{drawer, tree};

#[test]
fn placements() {
    let drawers = [drawer("direct", "R1"), drawer("held", "C1"), drawer("lost", "elsewhere"), drawer("wing", "w")];
    let built = TopologyContainment::build(&tree(false), &drawers);
    for (id, expected) in [
        ("direct", Some(("r1".to_owned(), None))),
        ("held", Some(("r2".to_owned(), Some("r2/0".to_owned())))),
        ("lost", None),
        ("wing", None),
    ] {
        assert_eq!(built.placements.get(id).cloned(), expected, "{id}");
    }
}

#[test]
fn chest_split() {
    // (drawers in c1, dead among them, c1 groups as (id, live), c2's group id).
    // Dead drawer d0001 has a tombstone instant; d0000 has only state
    // tombstoned (adjective raw 33) and is counted dead too.
    let rows: [(usize, usize, &[(&str, usize)], &str); 4] = [
        (0, 0, &[("r2/0", 0)], "r2/1"),
        (500, 0, &[("r2/0", 500)], "r2/1"),
        (501, 0, &[("r2/0", 500), ("r2/1", 1)], "r2/2"),
        (501, 2, &[("r2/0", 498), ("r2/1", 1)], "r2/2"),
    ];
    for (count, dead, groups, next) in rows {
        // Filed in reverse id order, so only the sort by drawer id puts d0500 last.
        let mut drawers: Vec<Drawer> = (0..count).rev().map(|i| drawer(&format!("d{i:04}"), "c1")).collect();
        for d in drawers.iter_mut().filter(|d| d.id.as_str() < "d0002").take(dead) {
            if d.id == "d0001" { d.tombstoned_at = Some(1_700_000_001) } else { d.adjective_bitmap = 33 }
        }
        let built = TopologyContainment::build(&tree(false), &drawers);
        let mut expected: Vec<_> = groups.iter()
            .map(|&(id, live)| json!({"id": id, "roomId": "r2", "liveDrawerCount": live, "hidden": false}))
            .collect();
        expected.push(json!({"id": next, "roomId": "r2", "liveDrawerCount": 0, "hidden": false}));
        assert_eq!(built.chest_groups, expected, "{count} drawers, {dead} dead");
        if count == 501 {
            assert_eq!(built.placements["d0499"].1.as_deref(), Some("r2/0"));
            assert_eq!(built.placements["d0500"].1.as_deref(), Some("r2/1"));
        }
    }
}

#[test]
fn hidden_and_names() {
    let mut dead_direct = drawer("dead-direct", "r1");
    dead_direct.adjective_bitmap = 33;
    let mut dead_chest = drawer("dead-chest", "c1");
    dead_chest.adjective_bitmap = 33;
    let mut stamped = drawer("stamped", "c1");
    stamped.tombstoned_at = Some(1_700_000_001);
    let drawers = [drawer("direct", "r1"), drawer("held", "c1"), dead_direct, dead_chest, stamped, drawer("stray", "other")];
    let built = TopologyContainment::build(&tree(true), &drawers);
    assert_eq!(built.wings, [json!({"id": "w", "liveDrawerCount": 2, "hidden": false, "name": "Wing"})]);
    assert_eq!(built.rooms, [
        json!({"id": "r1", "wingId": "w", "liveDrawerCount": 1, "hidden": false, "name": "First"}),
        json!({"id": "r2", "wingId": "w", "liveDrawerCount": 1, "hidden": true}),
    ]);
    assert_eq!(built.chest_groups, [
        json!({"id": "r2/0", "roomId": "r2", "liveDrawerCount": 1, "hidden": true}),
        json!({"id": "r2/1", "roomId": "r2", "liveDrawerCount": 0, "hidden": true}),
    ]);
}

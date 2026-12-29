// codechi:test rit
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// topology_level_tests.rs — the `/api/graph` v4 level builders, pure: snapshot JSON in,
// payload out, expected values worked out by hand from MOOT_MGR_SPEC §11. The route's level shapes are proved by
// tests/integration/topology_level_route_tests.rs; these cover the caps, the ordering and
// naming rules, and decoding.

use std::collections::{HashMap, HashSet};

use serde_json::{json, Value};

use moot_mgr::topology_bridges::topology_bridges;
use moot_mgr::topology_container_tallies::TopologyContainerTallies;
use moot_mgr::topology_edge_cap::topology_edge_cap;
use moot_mgr::topology_level::topology_level;
use moot_mgr::topology_level_container_decode::TopologyLevelContainerDecode;
use moot_mgr::topology_level_snapshot::TopologyLevelSnapshot;
use moot_mgr::topology_room_drawer_cap::topology_room_drawer_cap;
use moot_mgr::topology_wire_drawer::TopologyWireDrawer;
use moot_mgr::topology_wire_edge::TopologyWireEdge;

fn snapshot(value: Value) -> TopologyLevelSnapshot {
    TopologyLevelSnapshot::read(value.to_string().as_bytes()).unwrap()
}

fn drawer(value: Value) -> TopologyWireDrawer {
    TopologyWireDrawer::new(&serde_json::from_value(value).unwrap(), "r")
}

fn edge(source: &str, target: &str, edge_type: &str, weight: f64) -> TopologyWireEdge {
    TopologyWireEdge::new(&serde_json::from_value(json!({"source":source,"target":target,"edgeType":edge_type,"weight":weight})).unwrap())
}

#[test]
fn topology_level_snapshot_read() {
    let rows: [(Value, Option<(usize, usize, usize)>); 8] = [
        (json!({"nodes":[{"id":"a","nounType":0},{"id":"b"},{"id":"c","nounType":1}],"edges":[]}), Some((2, 0, 0))),
        (json!({"nodes":[{"id":"a","roomId":"r"}],"edges":[{"source":"a","target":"a","edgeType":"tunnel","createdTs":null,"tombstonedTs":null}],"wings":[{"id":"w"}],"rooms":[{"id":"r","wingId":"w"}],"structurePending":false}), Some((1, 1, 1))),
        (json!({"nodes":[{"nounType":0}],"edges":[]}), None),
        (json!({"nodes":[],"edges":[{"source":"a","target":"b"}]}), None),
        (json!({"nodes":[],"edges":[],"structurePending":true}), None),
        (json!({"nodes":[]}), None),
        (json!({"nodes":[{"id":"a","factCount":null,"centrality":null,"communityId":null,"representative":null}],
                "edges":[{"source":"a","target":"a","edgeType":"tunnel","weight":null}],"wings":null,"rooms":null,"chestGroups":null,
                "generatedTs":null,"structurePending":null}), Some((1, 0, 1))),
        (json!({"nodes":[],"edges":[],"wings":[{"id":"w","name":"Hush","liveDrawerCount":null,"hidden":null}]}), Some((0, 1, 0))),
    ];
    for (data, expected) in rows {
        let read = TopologyLevelSnapshot::read(data.to_string().as_bytes());
        assert_eq!(read.map(|s| (s.total_drawer_count(), s.wings.len(), s.live_edges().count())), expected, "{data}");
    }
    assert_eq!(TopologyLevelSnapshot::read(b"not json"), None);
    let nulls = snapshot(json!({"nodes":[{"id":"a","factCount":null,"centrality":null,"communityId":null,"representative":null}],
        "edges":[{"source":"a","target":"b","edgeType":"tunnel","weight":null}],
        "wings":[{"id":"w","name":"Hush","liveDrawerCount":null,"hidden":null}]}));
    assert_eq!(serde_json::to_value(TopologyWireDrawer::new(&nulls.nodes[0], "r")).unwrap(),
        json!({"id":"a","roomId":"r","factCount":0,"centrality":0.0,"communityId":0,"representative":false}));
    assert_eq!(TopologyWireEdge::new(&nulls.edges[0]).weight, 0.0);
    assert_eq!((nulls.wings[0].live_drawer_count, nulls.wings[0].hidden, nulls.wings[0].label()), (0, true, None));
}

#[test]
fn topology_level_snapshot_placement() {
    let s = snapshot(json!({"nodes":[
        {"id":"d1","roomId":"r1"},{"id":"d2","nounType":0,"roomId":"r2"},{"id":"d3","roomId":"gone"},
        {"id":"d4"},{"id":"f1","nounType":3,"roomId":"r1"}],
        "edges":[],"wings":[{"id":"w1"}],"rooms":[{"id":"r1","wingId":"w1"},{"id":"r2","wingId":"nowing"}]}));
    let expected: HashMap<&str, (&str, Option<&str>)> = HashMap::from([("d1", ("r1", Some("w1"))), ("d2", ("r2", None))]);
    assert_eq!(s.placement(), expected);
}

#[test]
fn topology_level_container_label() {
    let rows = [
        (json!({"id":"w","name":"Atrium","hidden":false}), Some("Atrium")),
        (json!({"id":"w","name":"Secret","hidden":true}), None),
        (json!({"id":"w","name":"Unmarked"}), None),
        (json!({"id":"w","hidden":false}), None),
    ];
    for (value, expected) in rows {
        let container: TopologyLevelContainerDecode = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(container.label().as_deref(), expected, "{value}");
    }
}

#[test]
fn topology_wire_drawer_new() {
    let rows = [
        (json!({"id":"d","sensitivity":"normal","udcCode":"001"}), Some("001")),
        (json!({"id":"d","sensitivity":"elevated","udcCode":"002"}), Some("002")),
        (json!({"id":"d","sensitivity":"restricted","udcCode":"003"}), None),
        (json!({"id":"d","sensitivity":"secret","udcCode":"004"}), None),
        (json!({"id":"d","udcCode":"005"}), None),
    ];
    for (value, expected) in rows {
        assert_eq!(drawer(value.clone()).udc_code.as_deref(), expected, "{value}");
    }
    let wire = serde_json::to_value(drawer(json!({"id":"d"}))).unwrap();
    assert_eq!(wire, json!({"id":"d","roomId":"r","factCount":0,"centrality":0.0,"communityId":0,"representative":false}));
}

#[test]
fn topology_container_tallies_by_container() {
    let s = snapshot(json!({"nodes":[
        {"id":"a","createdTs":"2020-01-02T00:00:00Z","lastActiveTs":"2020-01-03T00:00:00Z"},
        {"id":"b","createdTs":"2020-01-01T00:00:00Z","lastActiveTs":"2020-01-02T00:00:00Z"},
        {"id":"c"}],
        "edges":[
        {"source":"a","target":"b","edgeType":"tunnel"},{"source":"a","target":"c","edgeType":"tunnel"},
        {"source":"c","target":"x","edgeType":"kgFact"},{"source":"a","target":"b","edgeType":"nmf_bond"},
        {"source":"a","target":"b","edgeType":"kgFact","tombstonedTs":"2021-01-01T00:00:00Z"}]}));
    let room = |id: &str| match id { "a" | "b" => Some("r1"), "c" => Some("r2"), _ => None };
    let tallies = TopologyContainerTallies::by_container(&s, room);
    let expected = HashMap::from([
        ("r1", TopologyContainerTallies { tunnel_count: 2, kg_fact_count: 0, created_ts: Some("2020-01-01T00:00:00Z".into()), last_active_ts: Some("2020-01-03T00:00:00Z".into()) }),
        ("r2", TopologyContainerTallies { tunnel_count: 1, kg_fact_count: 1, created_ts: None, last_active_ts: None }),
    ]);
    assert_eq!(tallies, expected);
}

#[test]
fn topology_bridges_counts_pairs() {
    let s = snapshot(json!({"nodes":[], "edges":[
        {"source":"b1","target":"a1","edgeType":"tunnel"},{"source":"a2","target":"b2","edgeType":"tunnel"},
        {"source":"a1","target":"c1","edgeType":"tunnel"},{"source":"a1","target":"b1","edgeType":"kgFact"},
        {"source":"a1","target":"b1","edgeType":"nmf_bond"},{"source":"a1","target":"a2","edgeType":"tunnel"},
        {"source":"a1","target":"z","edgeType":"tunnel"},
        {"source":"a1","target":"c1","edgeType":"kgFact","tombstonedTs":"2021-01-01T00:00:00Z"}]}));
    let side = |id: &str| match id.as_bytes()[0] { b'a' => Some("A"), b'b' => Some("B"), b'c' => Some("C"), _ => None };
    let rows: Vec<Value> = topology_bridges(&s, side).iter().map(|b| serde_json::to_value(b).unwrap()).collect();
    assert_eq!(rows, vec![
        json!({"source":"A","target":"B","edgeType":"tunnel","edgeCount":2}),
        json!({"source":"A","target":"B","edgeType":"kgFact","edgeCount":1}),
        json!({"source":"A","target":"C","edgeType":"tunnel","edgeCount":1}),
    ]);
}

#[test]
fn topology_room_drawer_cap_orders_and_cuts() {
    let drawers = || vec![
        drawer(json!({"id":"c","centrality":0.9})),
        drawer(json!({"id":"b","centrality":0.5})),
        drawer(json!({"id":"a","centrality":0.5})),
        drawer(json!({"id":"r","centrality":0.1,"representative":true})),
    ];
    let rows: [(usize, &[&str], bool); 3] = [(4, &["r", "c", "a", "b"], false), (2, &["r", "c"], true), (0, &[], true)];
    for (limit, ids, cut) in rows {
        let (kept, was_cut) = topology_room_drawer_cap(drawers(), limit);
        assert_eq!(kept.iter().map(|d| d.id.as_str()).collect::<Vec<_>>(), ids, "limit {limit}");
        assert_eq!(was_cut, cut, "limit {limit}");
    }
}

#[test]
fn topology_edge_cap_keeps_spanning_forest() {
    let drawers = vec![drawer(json!({"id":"a","representative":true})), drawer(json!({"id":"b"})), drawer(json!({"id":"c"})), drawer(json!({"id":"d"}))];
    let mut edges = vec![edge("a", "b", "tunnel", 1.0), edge("b", "c", "tunnel", 0.8), edge("c", "d", "kgFact", 0.3)];
    for index in 0..20 {
        let (source, target) = if index % 2 == 0 { ("a", "d") } else { ("b", "c") };
        edges.push(edge(source, target, "nmf_bond", 0.2));
    }
    let bounded = topology_edge_cap(edges.clone(), &drawers, 3);
    assert_eq!(bounded.len(), 3);
    assert!(bounded.iter().all(|edge| edge.edge_type != "nmf_bond"));
    let endpoints: HashSet<&str> = bounded.iter().flat_map(|edge| [edge.source.as_str(), edge.target.as_str()]).collect();
    assert_eq!(endpoints, HashSet::from(["a", "b", "c", "d"]));
    let rows: [(usize, usize); 3] = [(23, 23), (100, 23), (0, 0)];
    for (limit, kept) in rows {
        assert_eq!(topology_edge_cap(edges.clone(), &drawers, limit).len(), kept, "limit {limit}");
    }
    let spill = topology_edge_cap(edges, &drawers, 4);
    assert_eq!(spill[3], edge("a", "d", "nmf_bond", 0.2));
    let triangle = vec![edge("a", "b", "tunnel", 1.0), edge("a", "c", "tunnel", 0.8), edge("b", "c", "tunnel", 0.9), edge("c", "d", "kgFact", 0.3)];
    assert_eq!(topology_edge_cap(triangle, &drawers, 3),
        vec![edge("a", "b", "tunnel", 1.0), edge("a", "c", "tunnel", 0.8), edge("c", "d", "kgFact", 0.3)]);
}

#[test]
fn topology_level_pending_and_envelope() {
    let pending = json!({"wireShape":"topology-v4","level":"room","focus":"r","estate":"all","structurePending":true,
        "totalDrawerCount":0,"truncated":false,"wings":[],"rooms":[],"chestGroups":[],"drawers":[],"edges":[],"wingBridges":[],"roomBridges":[]});
    let rows: [(Option<&[u8]>, Option<&str>); 4] = [
        (None, None),
        (Some(b"not json"), Some("")),
        (Some(br#"{"nodes":[],"edges":[],"structurePending":true,"generatedTs":"2020-01-01T00:00:00Z"}"#), None),
        (Some(br#"{"nodes":[{"nounType":0}],"edges":[]}"#), Some("")),
    ];
    for (data, estate) in rows {
        assert_eq!(serde_json::to_value(topology_level(data, "room", Some("r"), estate, 2_000, 2_000, 12_000)).unwrap(), pending, "{data:?}");
    }
    let data = br#"{"nodes":[{"id":"d1","roomId":"r1"},{"id":"d2"}],"edges":[],"generatedTs":"2020-01-01T00:00:00Z"}"#;
    let wings = serde_json::to_value(topology_level(Some(data), "wings", Some("ignored"), Some("ABC"), 2_000, 2_000, 12_000)).unwrap();
    assert_eq!(wings, json!({"wireShape":"topology-v4","level":"wings","estate":"ABC","structurePending":false,"generatedTs":"2020-01-01T00:00:00Z",
        "totalDrawerCount":2,"truncated":false,"wings":[],"rooms":[],"chestGroups":[],"drawers":[],"edges":[],"wingBridges":[],"roomBridges":[]}));
}

/// The Swift port's level fixture (TopologyLevelTests.swift): two wings (wb hidden, still named
/// "Vault"), three rooms (rb hidden, still named "Closet"), one chest group, six drawers (de and
/// df placed nowhere), one non-drawer node and eight edges (e4 tombstoned).
const LEVEL_SNAPSHOT: &str = r#"{"structurePending":false,"generatedTs":"2026-07-09T00:00:00Z","communities":[],
 "wings":[{"id":"wa","name":"North","hidden":false,"liveDrawerCount":3},{"id":"wb","name":"Vault","hidden":true,"liveDrawerCount":1}],
 "rooms":[{"id":"ra","wingId":"wa","name":"Study","hidden":false,"liveDrawerCount":2},
          {"id":"rb","wingId":"wa","name":"Closet","hidden":true,"liveDrawerCount":1},{"id":"rc","wingId":"wb","hidden":true,"liveDrawerCount":1}],
 "chestGroups":[{"id":"ra/0","roomId":"ra","hidden":false,"liveDrawerCount":2}],
 "nodes":[
  {"id":"da","nounType":0,"roomId":"ra","chestGroupId":"ra/0","createdTs":"2026-01-02","lastActiveTs":"2026-01-03",
   "sensitivity":"elevated","udcCode":"5","trust":"verbatim","state":"active","confidence":"high","factCount":1,
   "centrality":0.1,"communityId":2,"representative":false,"x":1},
  {"id":"db","nounType":0,"roomId":"ra","createdTs":"2026-01-01","lastActiveTs":"2026-01-05","tombstonedTs":"2026-01-06",
   "sensitivity":"secret","udcCode":"9","centrality":0.7},
  {"id":"dc","nounType":0,"roomId":"rb"},{"id":"dd","nounType":0,"roomId":"rc"},{"id":"de","nounType":0,"roomId":"nowhere"},
  {"id":"n1","nounType":1,"roomId":"ra"},{"id":"df"}],
 "edges":[
  {"source":"da","target":"db","edgeType":"tunnel","weight":0.5,"decayedWeight":0.5,"createdTs":null,"tombstonedTs":null,
   "kind":"bridge","lifecycle":"active","strength":"strong","contested":false},
  {"source":"db","target":"dc","edgeType":"tunnel","weight":1,"tombstonedTs":null},
  {"source":"dc","target":"dd","edgeType":"kgFact","weight":1},
  {"source":"da","target":"dd","edgeType":"tunnel","weight":1,"tombstonedTs":"2026-01-08"},
  {"source":"da","target":"db","edgeType":"nmf_bond","weight":0.2},
  {"source":"da","target":"n1","edgeType":"kgFact","weight":1},
  {"source":"dd","target":"da","edgeType":"tunnel","weight":1},
  {"source":"db","target":"dd","edgeType":"tunnel","weight":1}]}"#;

/// Room r names a wing ("ghost") the snapshot does not list; room s is in wing w.
const UNLISTED_WING: &str = r#"{"nodes":[{"id":"x","roomId":"r"},{"id":"y","roomId":"s"}],
 "edges":[{"source":"x","target":"y","edgeType":"tunnel"}],
 "wings":[{"id":"w","hidden":false,"liveDrawerCount":1}],
 "rooms":[{"id":"r","wingId":"ghost","name":"Den","hidden":false,"liveDrawerCount":1},
          {"id":"s","wingId":"w","hidden":false,"liveDrawerCount":1}]}"#;

/// The envelope with every array empty, then `with` merged over it; a null in `with` removes
/// that key.
fn envelope(level: &str, focus: Option<&str>, with: Value) -> Value {
    let mut payload = json!({"wireShape":"topology-v4","level":level,"estate":"all","structurePending":false,
        "generatedTs":"2026-07-09T00:00:00Z","totalDrawerCount":6,"truncated":false,"wings":[],"rooms":[],"chestGroups":[],
        "drawers":[],"edges":[],"wingBridges":[],"roomBridges":[]});
    let object = payload.as_object_mut().unwrap();
    if let Some(focus) = focus { object.insert("focus".into(), json!(focus)); }
    for (key, value) in with.as_object().unwrap() {
        if value.is_null() { object.remove(key); } else { object.insert(key.clone(), value.clone()); }
    }
    payload
}

#[test]
fn topology_level_payload_rows() {
    let wa = json!({"createdTs":"2026-01-01","drawerCount":3,"hidden":false,"id":"wa","kgFactCount":2,"label":"North","lastActiveTs":"2026-01-05","roomCount":2,"tunnelCount":4});
    let ra = json!({"chestGroupCount":1,"createdTs":"2026-01-01","drawerCount":2,"hidden":false,"id":"ra","kgFactCount":1,"label":"Study","lastActiveTs":"2026-01-05","tunnelCount":4,"wingId":"wa"});
    let rb = json!({"chestGroupCount":0,"drawerCount":1,"hidden":true,"id":"rb","kgFactCount":1,"tunnelCount":1,"wingId":"wa"});
    let group = json!({"drawerCount":2,"hidden":false,"id":"ra/0","roomId":"ra"});
    let da = json!({"centrality":0.1,"chestGroupId":"ra/0","communityId":2,"confidence":"high","createdTs":"2026-01-02","factCount":1,"id":"da","lastActiveTs":"2026-01-03","representative":false,"roomId":"ra","sensitivity":"elevated","state":"active","trust":"verbatim","udcCode":"5"});
    let db = json!({"centrality":0.7,"communityId":0,"createdTs":"2026-01-01","factCount":0,"id":"db","lastActiveTs":"2026-01-05","representative":false,"roomId":"ra","sensitivity":"secret","tombstonedTs":"2026-01-06"});
    let e1 = json!({"contested":false,"edgeType":"tunnel","kind":"bridge","lifecycle":"active","source":"da","strength":"strong","target":"db","weight":0.5});
    let e5 = json!({"edgeType":"nmf_bond","source":"da","target":"db","weight":0.2});
    let room = |with: Value| envelope("room", Some("ra"), with);
    let rows: Vec<(&str, &str, &'static str, Option<&str>, [usize; 3], Value)> = vec![
        ("wing: bridges past the budget are cut", LEVEL_SNAPSHOT, "wing", Some("wa"), [0, 2_000, 12_000],
         envelope("wing", Some("wa"), json!({"truncated":true,"wings":[wa],"rooms":[ra, rb]}))),
        ("room: centrality orders drawers, live edges between them", LEVEL_SNAPSHOT, "room", Some("ra"), [2_000, 2_000, 12_000],
         room(json!({"wings":[wa],"rooms":[ra],"chestGroups":[group],"drawers":[db, da],"edges":[e1, e5]}))),
        ("room: drawers past the budget are cut with their edges", LEVEL_SNAPSHOT, "room", Some("ra"), [2_000, 1, 12_000],
         room(json!({"truncated":true,"wings":[wa],"rooms":[ra],"chestGroups":[group],"drawers":[db]}))),
        ("room: edges past the budget keep the structural one", LEVEL_SNAPSHOT, "room", Some("ra"), [2_000, 2_000, 1],
         room(json!({"truncated":true,"wings":[wa],"rooms":[ra],"chestGroups":[group],"drawers":[db, da],"edges":[e1]}))),
        ("a wing missing hidden is hidden and has no label", r#"{"nodes":[],"edges":[],"wings":[{"id":"w","name":"Hush"}]}"#, "wings", None, [2_000, 2_000, 12_000],
         envelope("wings", None, json!({"generatedTs":null,"totalDrawerCount":0,
             "wings":[{"drawerCount":0,"hidden":true,"id":"w","kgFactCount":0,"roomCount":0,"tunnelCount":0}]}))),
        ("a room missing hidden and wingId has no label, no wingId and no wing",
         r#"{"nodes":[],"edges":[],"wings":[{"id":"w","hidden":false}],"rooms":[{"id":"t","name":"Nook"}]}"#, "room", Some("t"), [2_000, 2_000, 12_000],
         envelope("room", Some("t"), json!({"generatedTs":null,"totalDrawerCount":0,
             "rooms":[{"chestGroupCount":0,"drawerCount":0,"hidden":true,"id":"t","kgFactCount":0,"tunnelCount":0}]}))),
        ("wings: a room of an unlisted wing adds no wing tally and no wing bridge", UNLISTED_WING, "wings", None, [2_000, 2_000, 12_000],
         envelope("wings", None, json!({"generatedTs":null,"totalDrawerCount":2,
             "wings":[{"drawerCount":1,"hidden":false,"id":"w","kgFactCount":0,"roomCount":1,"tunnelCount":1}]}))),
        ("room: a room of an unlisted wing still serves its drawers", UNLISTED_WING, "room", Some("r"), [2_000, 2_000, 12_000],
         envelope("room", Some("r"), json!({"generatedTs":null,"totalDrawerCount":2,
             "rooms":[{"chestGroupCount":0,"drawerCount":1,"hidden":false,"id":"r","kgFactCount":0,"label":"Den","tunnelCount":1,"wingId":"ghost"}],
             "drawers":[{"centrality":0.0,"communityId":0,"factCount":0,"id":"x","representative":false,"roomId":"r"}]}))),
    ];
    for (name, data, level, focus, [bridges, drawers, edges], expected) in rows {
        let payload = topology_level(Some(data.as_bytes()), level, focus, None, bridges, drawers, edges);
        let body = serde_json::to_string(&payload).unwrap();
        assert_eq!(serde_json::to_value(&payload).unwrap(), expected, "{name}");
        for name_withheld in ["Vault", "Closet", "Hush", "Nook"] {
            assert!(!body.contains(name_withheld), "{name}: {body}");
        }
    }
}

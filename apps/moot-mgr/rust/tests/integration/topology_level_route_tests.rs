// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
// The shared snapshot and the full level-by-level wire contract are kept together for this route.
use serde_json::{json, Value};
use crate::common::daemon_stub::{DaemonStub, StubResponse};
use crate::http_gate_tests as gate;
use crate::topology_estates_route_tests::Host;

const ESTATE: &str = "abcdef01-1234-5678-9abc-def012345678";
const W1: &str = "aaaaaaaa-0000-0000-0000-000000000001";
const W2: &str = "bbbbbbbb-0000-0000-0000-000000000002";
const R1: &str = "cccccccc-0000-0000-0000-000000000001";
const R2: &str = "dddddddd-0000-0000-0000-000000000002";
const R3: &str = "eeeeeeee-0000-0000-0000-000000000003";
const D1: &str = "10000000-0000-0000-0000-000000000001";
const D2: &str = "20000000-0000-0000-0000-000000000002";
const D3: &str = "30000000-0000-0000-0000-000000000003";
const D4: &str = "40000000-0000-0000-0000-000000000004";
const D5: &str = "50000000-0000-0000-0000-000000000005";
const D6: &str = "60000000-0000-0000-0000-000000000006";
const G0: &str = "cccccccc-0000-0000-0000-000000000001/0";
const G1: &str = "cccccccc-0000-0000-0000-000000000001/1";
const G2: &str = "dddddddd-0000-0000-0000-000000000002/0";
const TS: &str = "2023-11-14T22:13:20.000Z";

fn host(with_snapshot: bool) -> (Host, DaemonStub) {
    let daemon = DaemonStub::spawn(vec![("/api/admin/estates", StubResponse::json(200,
        r#"{"hosted":[{"estateUUID":"abcdef01-1234-5678-9abc-def012345678","estateName":"First","kind":"GLK","backend":"SQLite","mountState":"mounted"}]}"#))]);
    let host = Host::fresh(Some(daemon.base_url()));
    if with_snapshot {
        let data = json!({
            "structurePending":false,"generatedTs":TS,"communities":[],
            "wings":[{"id":W1,"name":"Atrium","hidden":false,"liveDrawerCount":4},
                     {"id":W2,"name":"SecretWing","hidden":true,"liveDrawerCount":1}],
            "rooms":[{"id":R1,"wingId":W1,"name":"Reading","hidden":false,"liveDrawerCount":3},
                     {"id":R2,"wingId":W1,"name":"HiddenRoom","hidden":true,"liveDrawerCount":1},
                     {"id":R3,"wingId":W2,"hidden":true,"liveDrawerCount":1}],
            "chestGroups":[{"id":G0,"roomId":R1,"hidden":false,"liveDrawerCount":1},
                           {"id":G1,"roomId":R1,"hidden":true,"liveDrawerCount":1},
                           {"id":G2,"roomId":R2,"hidden":true,"liveDrawerCount":1}],
            "nodes":[
                {"id":D1,"nounType":0,"roomId":R1,"chestGroupId":G0,"createdTs":"2020-01-01T00:00:00Z","lastActiveTs":"2020-01-04T00:00:00Z","sensitivity":"normal","udcCode":"001","trust":"verbatim","state":"active","confidence":"high","factCount":4,"centrality":0.8,"communityId":1,"representative":false},
                {"id":D2,"nounType":0,"roomId":R1,"chestGroupId":G1,"createdTs":"2020-01-02T00:00:00Z","lastActiveTs":"2020-01-05T00:00:00Z","sensitivity":"restricted","udcCode":"999","trust":"ambient","state":"active","confidence":"low","factCount":2,"centrality":0.2,"communityId":1,"representative":true},
                {"id":D3,"nounType":0,"roomId":R1,"createdTs":"2020-01-03T00:00:00Z","lastActiveTs":"2020-01-06T00:00:00Z","centrality":0.1,"communityId":2,"representative":false},
                {"id":D4,"nounType":0,"roomId":R2,"chestGroupId":G2,"createdTs":"2019-01-01T00:00:00Z","lastActiveTs":"2021-01-01T00:00:00Z","centrality":0.3,"communityId":2,"representative":false},
                {"id":D5,"nounType":0,"roomId":R3,"createdTs":"2022-01-01T00:00:00Z","lastActiveTs":"2022-02-01T00:00:00Z","centrality":0.4,"communityId":3,"representative":false},
                {"id":D6,"nounType":0,"centrality":0.5,"communityId":3,"representative":false}],
            "edges":[
                {"source":D1,"target":D2,"edgeType":"tunnel","weight":1.0,"decayedWeight":1.0,"tombstonedTs":null,"kind":"semantic"},
                {"source":D2,"target":D4,"edgeType":"tunnel","weight":1.0,"decayedWeight":1.0,"tombstonedTs":null},
                {"source":D3,"target":D5,"edgeType":"tunnel","weight":1.0,"decayedWeight":1.0,"tombstonedTs":null},
                {"source":D1,"target":D5,"edgeType":"kgFact","weight":1.0,"decayedWeight":1.0,"tombstonedTs":null},
                {"source":D1,"target":D3,"edgeType":"nmf_bond","weight":1.0,"decayedWeight":1.0,"tombstonedTs":null},
                {"source":D1,"target":D4,"edgeType":"tunnel","weight":1.0,"decayedWeight":1.0,"tombstonedTs":"2023-01-01T00:00:00Z"}]
        });
        host.host.manager_handle().lock().unwrap().stats_store().unwrap()
            .write_topology_snapshot(&ESTATE.to_ascii_uppercase(), 1_700_000_000.0, &data.to_string(), None).unwrap();
    }
    (host, daemon)
}

fn request(host: &Host, level: &str, focus: Option<&str>) -> (String, String) {
    let mut path = format!("/api/graph?estate={ESTATE}&level={level}");
    if let Some(focus) = focus { path.push_str(&format!("&focus={focus}")); }
    let reply = gate::exchange(host.port(), &gate::request("GET", &path, &[("Host", "127.0.0.1")], b""));
    (reply.status_line.clone(), reply.body_text())
}

fn level(host: &Host, name: &str, focus: Option<&str>) -> Value {
    let (status, body) = request(host, name, focus);
    assert_eq!(status, "HTTP/1.1 200 OK", "{body}");
    serde_json::from_str(&body).unwrap()
}

fn includes(actual: &Value, expected: Value) {
    for (key, value) in expected.as_object().unwrap() {
        assert_eq!(actual.get(key), Some(value), "{key}: {actual}");
    }
}

fn empty_arrays(payload: &Value, keys: &[&str]) {
    for key in keys { assert_eq!(payload[*key], json!([]), "{key}"); }
}

#[test]
fn topology_level_wings() {
    let (host, _daemon) = host(true);
    let p = level(&host, "wings", None);
    includes(&p, json!({"wireShape":"topology-v4","level":"wings","estate":ESTATE,"structurePending":false,"generatedTs":TS,"totalDrawerCount":6,"truncated":false}));
    assert!(p.get("focus").is_none());
    assert_eq!(p["wings"], json!([
        {"id":W1,"label":"Atrium","hidden":false,"roomCount":2,"drawerCount":4,"tunnelCount":3,"kgFactCount":1,"createdTs":"2019-01-01T00:00:00Z","lastActiveTs":"2021-01-01T00:00:00Z"},
        {"id":W2,"hidden":true,"roomCount":1,"drawerCount":1,"tunnelCount":1,"kgFactCount":1,"createdTs":"2022-01-01T00:00:00Z","lastActiveTs":"2022-02-01T00:00:00Z"}]));
    assert_eq!(p["wingBridges"], json!([
        {"source":W1,"target":W2,"edgeType":"kgFact","edgeCount":1},
        {"source":W1,"target":W2,"edgeType":"tunnel","edgeCount":1}]));
    empty_arrays(&p, &["rooms","chestGroups","drawers","edges","roomBridges"]);
}

#[test]
fn topology_level_wing() {
    let (host, _daemon) = host(true);
    let p = level(&host, "wing", Some(W1));
    includes(&p, json!({"level":"wing","focus":W1,"structurePending":false,"totalDrawerCount":6,"truncated":false}));
    assert_eq!(p["wings"].as_array().unwrap().len(), 1);
    assert_eq!(p["wings"][0]["id"], W1);
    assert_eq!(p["rooms"], json!([
        {"id":R1,"wingId":W1,"label":"Reading","hidden":false,"chestGroupCount":2,"drawerCount":3,"tunnelCount":3,"kgFactCount":1,"createdTs":"2020-01-01T00:00:00Z","lastActiveTs":"2020-01-06T00:00:00Z"},
        {"id":R2,"wingId":W1,"hidden":true,"chestGroupCount":1,"drawerCount":1,"tunnelCount":1,"kgFactCount":0,"createdTs":"2019-01-01T00:00:00Z","lastActiveTs":"2021-01-01T00:00:00Z"}]));
    assert_eq!(p["roomBridges"], json!([{"source":R1,"target":R2,"edgeType":"tunnel","edgeCount":1}]));
    empty_arrays(&p, &["chestGroups","drawers","edges","wingBridges"]);
    let unknown = level(&host, "wing", Some("ffffffff-0000-0000-0000-000000000000"));
    assert_eq!(unknown["structurePending"], false);
    empty_arrays(&unknown, &["wings","rooms","chestGroups","drawers","edges","wingBridges","roomBridges"]);
}

#[test]
fn topology_level_room() {
    let (host, _daemon) = host(true);
    let p = level(&host, "room", Some(R1));
    includes(&p, json!({"level":"room","focus":R1,"structurePending":false,"totalDrawerCount":6,"truncated":false}));
    assert_eq!(p["wings"].as_array().unwrap().len(), 1);
    assert_eq!(p["wings"][0]["id"], W1);
    assert_eq!(p["rooms"].as_array().unwrap().len(), 1);
    assert_eq!(p["rooms"][0]["id"], R1);
    assert_eq!(p["chestGroups"], json!([
        {"id":G0,"roomId":R1,"hidden":false,"drawerCount":1},
        {"id":G1,"roomId":R1,"hidden":true,"drawerCount":1}]));
    assert_eq!(p["drawers"].as_array().unwrap().len(), 3);
    includes(&p["drawers"][0], json!({"id":D2,"roomId":R1,"chestGroupId":G1,"sensitivity":"restricted","trust":"ambient","state":"active","confidence":"low","factCount":2,"centrality":0.2,"communityId":1,"representative":true}));
    includes(&p["drawers"][1], json!({"id":D1,"roomId":R1,"chestGroupId":G0,"sensitivity":"normal","udcCode":"001","trust":"verbatim","state":"active","confidence":"high","factCount":4,"centrality":0.8,"communityId":1,"representative":false}));
    includes(&p["drawers"][2], json!({"id":D3,"roomId":R1,"factCount":0,"centrality":0.1,"communityId":2,"representative":false}));
    assert!(p["drawers"][0].get("udcCode").is_none());
    assert!(p["drawers"][2].get("chestGroupId").is_none());
    for drawer in p["drawers"].as_array().unwrap() {
        assert!(drawer.get("tombstonedTs").is_none());
        assert!(drawer.get("label").is_none());
    }
    let edges = p["edges"].as_array().unwrap();
    assert_eq!(edges.len(), 2);
    assert!(edges.contains(&json!({"source":D1,"target":D2,"edgeType":"tunnel","weight":1.0,"kind":"semantic"})));
    assert!(edges.contains(&json!({"source":D1,"target":D3,"edgeType":"nmf_bond","weight":1.0})));
    empty_arrays(&p, &["wingBridges","roomBridges"]);
}

#[test]
fn topology_level_refusals() {
    let (host, _daemon) = host(true);
    for (name, error) in [("estate","unknown topology level"),("community","unknown topology level"),("local","unknown topology level"),("bogus","unknown topology level"),("wing","topology focus required"),("room","topology focus required")] {
        let (status, body) = request(&host, name, None);
        assert_eq!(status, "HTTP/1.1 400 Bad Request", "{name}: {body}");
        assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), json!({"error":error}), "{name}");
    }
}

#[test]
fn topology_level_pending() {
    let (host, _daemon) = host(false);
    let p = level(&host, "wings", None);
    includes(&p, json!({"wireShape":"topology-v4","level":"wings","estate":ESTATE,"structurePending":true,"totalDrawerCount":0,"truncated":false}));
    assert!(p.get("generatedTs").is_none());
    empty_arrays(&p, &["wings","rooms","chestGroups","drawers","edges","wingBridges","roomBridges"]);
}

#[test]
fn topology_level_withholds_hidden_names() {
    let (host, _daemon) = host(true);
    for (name, focus) in [("wings",None),("wing",Some(W1)),("wing",Some(W2)),("room",Some(R1)),("room",Some(R2)),("room",Some(R3))] {
        let (status, body) = request(&host, name, focus);
        assert_eq!(status, "HTTP/1.1 200 OK", "{name}: {body}");
        assert!(!body.contains("SecretWing"), "{name}: {body}");
        assert!(!body.contains("HiddenRoom"), "{name}: {body}");
        let payload: Value = serde_json::from_str(&body).unwrap();
        assert!(payload["rooms"].is_array(), "rooms: {body}");
        for room in payload["rooms"].as_array().unwrap() {
            assert!(!room["id"].as_str().unwrap().contains(room["wingId"].as_str().unwrap()));
        }
    }
}

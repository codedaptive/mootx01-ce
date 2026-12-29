// codechi:test rit
use std::io::{Read, Write};
use std::net::TcpStream;

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use aria_mcp::server::RuntimeEstate;
use aria_mcp::estate_host::{EstateHost, EstateHostConfig, EstateHostOwnership};
use serving_lib::JsonValue;
use aria_mcp::http_server::{bind_loopback, serve_once};
use locus_kit::drawer::Drawer;
use serde_json::Value;

fn vector() -> Value {
    serde_json::from_str(include_str!("../../../Tests/Conformance/aria_read_snapshot_bytes.json")).unwrap()
}

fn dispatcher(registry: EstateRegistry) -> Dispatcher {
    Dispatcher::new(registry, "test", "1", "test", None)
}

fn insert(registry: &EstateRegistry, code: &str, tombstoned: bool) {
    let mut drawer = Drawer::new(uuid::Uuid::new_v4().to_string(), "fixture", "parent", "test", 1, "test-model");
    drawer.udc_code = code.into();
    drawer.tombstoned_at = tombstoned.then_some(2);
    registry.default.store.add_drawer(&drawer, 1).unwrap();
}

fn round_trip_get(path: &str, dispatcher: &Dispatcher) -> (u16, Vec<u8>) {
    let listener = bind_loopback(0).expect("bind loopback");
    let mut client = TcpStream::connect(("127.0.0.1", listener.local_addr().unwrap().port())).unwrap();
    write!(client, "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\n\r\n").unwrap();
    serve_once(&listener, dispatcher, 4 * 1024 * 1024, None);
    let mut response = Vec::new();
    client.read_to_end(&mut response).unwrap();
    let sep = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
    let head = std::str::from_utf8(&response[..sep]).unwrap();
    let status = head.lines().next().unwrap().split_whitespace().nth(1).unwrap().parse().unwrap();
    (status, response[sep + 4..].to_vec())
}

#[test]
fn admin_estates_bytes_match_the_shared_vector() {
    let vector = vector();
    let mut registry = EstateRegistry::new_inmemory_bare();
    registry.default.estate_name = vector["adminEstates"]["estateName"].as_str().unwrap().into();
    let id = registry.default.estate_id.to_string();
    let expected = vector["adminEstates"]["body"].as_str().unwrap().replace("{estateUUID}", &id);
    let snapshot = dispatcher(registry).admin_estates_snapshot();
    assert_eq!(snapshot.status, 200);
    assert_eq!(snapshot.body, expected.as_bytes());
}

#[test]
fn lattice_bytes_match_the_shared_vector() {
    let vector = vector();
    let registry = EstateRegistry::new_inmemory_bare();
    for code in vector["lattice"]["udcCodes"].as_array().unwrap() {
        insert(&registry, code.as_str().unwrap(), false);
    }
    let snapshot = dispatcher(registry).lattice_snapshot();
    assert_eq!(snapshot.status, 200);
    assert_eq!(snapshot.body, vector["lattice"]["body"].as_str().unwrap().as_bytes());
}

#[test]
fn lattice_ties_order_by_code_ascending() {
    let registry = EstateRegistry::new_inmemory_bare();
    insert(&registry, "005", false);
    insert(&registry, "004", false);
    let snapshot = dispatcher(registry).lattice_snapshot();
    assert_eq!(snapshot.status, 200);
    assert_eq!(snapshot.body, br#"{"addresses":[{"code":"004","count":1},{"code":"005","count":1}]}"#);
}

#[test]
fn lattice_omits_empty_and_unclassified_codes() {
    let registry = EstateRegistry::new_inmemory_bare();
    for code in ["", "000", "004"] {
        insert(&registry, code, false);
    }
    let snapshot = dispatcher(registry).lattice_snapshot();
    assert_eq!(snapshot.status, 200);
    assert_eq!(snapshot.body, br#"{"addresses":[{"code":"004","count":1}]}"#);
}

#[test]
fn lattice_empty_estate_is_an_empty_list() {
    let snapshot = dispatcher(EstateRegistry::new_inmemory_bare()).lattice_snapshot();
    assert_eq!(snapshot.status, 200);
    assert_eq!(snapshot.body, br#"{"addresses":[]}"#);
}

#[test]
fn lattice_omits_tombstoned_drawers() {
    let registry = EstateRegistry::new_inmemory_bare();
    insert(&registry, "004", false);
    insert(&registry, "005", true);
    let snapshot = dispatcher(registry).lattice_snapshot();
    assert_eq!(snapshot.status, 200);
    assert_eq!(snapshot.body, br#"{"addresses":[{"code":"004","count":1}]}"#);
}

#[test]
fn closed_estate_has_closed_backend_and_mount_and_sorted_keys() {
    let registry = EstateRegistry::new_inmemory_bare();
    registry.coord.lock().unwrap().close(&registry.default.handle).unwrap();
    let snapshot = dispatcher(registry).admin_estates_snapshot();
    assert_eq!(snapshot.status, 200);
    let listing: Value = serde_json::from_slice(&snapshot.body).unwrap();
    let entries = listing["hosted"].as_array().unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0]["backend"], "closed");
    assert_eq!(entries[0]["mountState"], "closed");
    let keys: Vec<_> = entries[0].as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, ["backend", "dutyState", "estateName", "estateUUID", "kind", "mountState"]);
}

#[test]
fn hosted_listing_bytes_equal_admin_snapshot() {
    let registry = EstateRegistry::new_inmemory_bare();
    let dispatcher = dispatcher(registry);
    let snapshot = dispatcher.admin_estates_snapshot();
    assert_eq!(snapshot.status, 200);
    assert_eq!(serde_json::to_vec(&dispatcher.hosted_estates_listing()).unwrap(), snapshot.body);
}

#[test]
fn mounted_host_roster_lists_not_started_duty_state() {
    let registry = EstateRegistry::new_inmemory_bare();
    let mounted = registry.open_mount(RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT })
        .expect("a transient in-memory mount must open");
    let estate_id = mounted.estate_id;
    let host = EstateHost::new(mounted, EstateHostConfig::new(EstateHostOwnership::Caller, 0));
    let snapshot = dispatcher(registry).with_estate_hosts(vec![host.status()]).admin_estates_snapshot();
    assert_eq!(snapshot.status, 200);
    let listing: Value = serde_json::from_slice(&snapshot.body).unwrap();
    let entry = listing["hosted"].as_array().unwrap().iter()
        .find(|entry| entry["estateUUID"] == estate_id.to_string())
        .expect("the rostered estate is listed");
    assert_eq!(entry["dutyState"], "notStarted");
}

#[test]
fn admin_listing_lists_a_registered_and_hosted_estate_once() {
    let mut registry = EstateRegistry::new_inmemory_bare();
    let extra_id = registry.register_inmemory("admin-listing-dedupe");
    let args = [("estateID".to_string(), JsonValue::String(extra_id.to_string()))].into_iter().collect();
    let extra = registry.resolve(&args, "estateID").unwrap().clone();
    let host = EstateHost::new(extra, EstateHostConfig::new(EstateHostOwnership::Caller, 0));
    let snapshot = dispatcher(registry).with_estate_hosts(vec![host.status()]).admin_estates_snapshot();
    assert_eq!(snapshot.status, 200);
    let listing: Value = serde_json::from_slice(&snapshot.body).unwrap();
    let hosted = listing["hosted"].as_array().unwrap();
    assert_eq!(hosted.len(), 2);
    let rows: Vec<_> = hosted.iter().filter(|row| row["estateUUID"] == extra_id.to_string()).collect();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["dutyState"], "notStarted");
}

#[test]
fn open_lane_serves_the_snapshot_bytes() {
    let vector = vector();
    let mut registry = EstateRegistry::new_inmemory_bare();
    registry.default.estate_name = vector["adminEstates"]["estateName"].as_str().unwrap().into();
    for code in vector["lattice"]["udcCodes"].as_array().unwrap() {
        insert(&registry, code.as_str().unwrap(), false);
    }
    let dispatcher = dispatcher(registry);
    let lattice = dispatcher.lattice_snapshot();
    let admin = dispatcher.admin_estates_snapshot();
    assert_eq!(round_trip_get("/api/lattice", &dispatcher), (lattice.status, lattice.body));
    assert_eq!(round_trip_get("/api/admin/estates", &dispatcher), (admin.status, admin.body));
}

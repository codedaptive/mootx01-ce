// codechi:test rit
//! The comparison lenses (`moot_lens_overlap`, `moot_lens_divergence`) resolve
//! `comparison_estate_id` against the registered peers only. These tests drive
//! the shipped `tools/call` path (dispatcher -> `execute_recall` ->
//! `CoordinatorRecallLensLower`), because the property under test is which
//! estates that path may read, not what the lower does on its own.
//!
//! A mounted estate is opened into the same coordinator as the default and the
//! registered peers (`EstateRegistry::open_mount`) but is deliberately not
//! addressable from the wire, so its id must be refused exactly like an
//! unregistered one.

use std::collections::BTreeMap;

use crate::test_support;

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use serving_lib::JsonValue;
use aria_mcp::server::RuntimeEstate;
use test_support::SelectedV2Session;

const COMPARISON_TOOLS: [&str; 2] = ["moot_lens_overlap", "moot_lens_divergence"];

fn comparison_args(estate_id: &str) -> BTreeMap<String, JsonValue> {
    let mut values = BTreeMap::new();
    values.insert(
        "comparison_estate_id".to_owned(),
        JsonValue::try_from(serde_json::json!(estate_id)).unwrap(),
    );
    values
}


/// The UUID of the single registered peer: the open estate that is not the
/// serving estate.
fn peer_handle_uuid(session: &SelectedV2Session) -> String {
    let peers: Vec<_> = session
        .coord
        .lock()
        .unwrap()
        .handles()
        .into_iter()
        .filter(|handle| handle.estate_uuid != session.default.handle.estate_uuid)
        .collect();
    assert_eq!(peers.len(), 1, "exactly one registered peer is open");
    uuid::Uuid::from_bytes(peers[0].estate_uuid).hyphenated().to_string()
}

/// A mounted estate open in the shared coordinator is not a readable
/// comparison estate: both lenses refuse its id with `lens_unavailable`.
#[test]
fn comparison_lenses_refuse_a_mounted_estate() {
    let registry = EstateRegistry::new_inmemory_bare();
    let mount = registry
        .open_mount(RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT })
        .expect("a transient in-memory mount must open into the shared coordinator");
    let mount_id = uuid::Uuid::from_bytes(mount.handle.estate_uuid).hyphenated().to_string();
    let session = SelectedV2Session::new(registry);
    // Guard against a vacuous pass: the mount really is open in the coordinator
    // the lens resolves against.
    assert!(
        session.coord.lock().unwrap().handles().contains(&mount.handle),
        "the mount must be open in the shared coordinator"
    );
    for tool in COMPARISON_TOOLS {
        let result = session
            .call(tool, &comparison_args(&mount_id))
            .expect("a mounted comparison id is an operational refusal, not a transport fault");
        assert_eq!(result["isError"], serde_json::json!(true), "{tool}: {result:?}");
        assert_eq!(
            result["structuredContent"]["error"]["code"], "lens_unavailable",
            "{tool}: {result:?}"
        );
    }
}

/// A registered peer (an entry in `registry.extras`) is a readable comparison
/// estate: both lenses return a reading.
#[test]
fn comparison_lenses_read_a_registered_peer() {
    let mut registry = EstateRegistry::new_inmemory_bare();
    registry.register_inmemory("comparison-peer");
    let session = SelectedV2Session::new(registry);
    // The lens compares against the estate's handle UUID, which is the id the
    // coordinator reports, so read the peer's id from the coordinator: the one
    // open estate that is not the serving estate.
    let peer_id = peer_handle_uuid(&session);
    for tool in COMPARISON_TOOLS {
        let result = session
            .call(tool, &comparison_args(&peer_id))
            .expect("a registered peer comparison must dispatch");
        assert_eq!(result["isError"], serde_json::json!(false), "{tool}: {result:?}");
        assert_eq!(result["structuredContent"]["tool"], tool, "{result:?}");
        assert!(
            result["structuredContent"]["data"].is_object(),
            "{tool} must return typed data: {result:?}"
        );
    }
}

/// The serving estate's own handle is refused even when peers are registered.
#[test]
fn comparison_lenses_refuse_the_serving_estate_with_peers_registered() {
    let mut registry = EstateRegistry::new_inmemory_bare();
    registry.register_inmemory("comparison-peer");
    let session = SelectedV2Session::new(registry);
    // The lens matches the comparison id against the handle UUID the coordinator
    // reports, not the registry key `estate_id`. That key is a random Uuid minted
    // by the registry and is carried by no handle, so sending it would be refused
    // for matching nothing rather than for naming the serving estate. The handle
    // UUID is the id the self-comparison filter in `comparison_handle` removes.
    let own_id = uuid::Uuid::from_bytes(session.default.handle.estate_uuid).hyphenated().to_string();
    for tool in COMPARISON_TOOLS {
        let result = session
            .call(tool, &comparison_args(&own_id))
            .expect("a self comparison is an operational refusal, not a transport fault");
        assert_eq!(result["isError"], serde_json::json!(true), "{tool}: {result:?}");
        assert_eq!(
            result["structuredContent"]["error"]["code"], "lens_unavailable",
            "{tool}: {result:?}"
        );
    }
}

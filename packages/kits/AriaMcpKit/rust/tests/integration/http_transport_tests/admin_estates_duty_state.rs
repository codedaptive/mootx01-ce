//! GET /api/admin/estates duty state and mounts, checked against the shared
//! admin-estates shape fixture both ports read.

use std::collections::BTreeSet;

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::estate_host::{EstateHost, EstateHostOwnership};
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use aria_mcp::server::RuntimeEstate;

use crate::hermetic_config::hermetic_config;
use crate::scratch;
use scratch::ScratchDir;

use super::support::round_trip_get_with;

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - /api/admin/estates: duty state and mounts
// ─────────────────────────────────────────────────────────────────────────────
//
// Every entry has the shape in the shared fixture
// `Tests/Conformance/aria_admin_estates_shape.json`, which the Swift port reads
// too. The roster is the `EstateHostStatus` list handed to the dispatcher with
// `with_estate_hosts`: one status per EstateHost in the serve.

/// The shared admin-estates shape fixture both ports read.
fn admin_estates_shape() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../../Tests/Conformance/aria_admin_estates_shape.json"))
        .expect("the admin-estates shape fixture must parse")
}

/// The string list the fixture holds under `key`.
fn fixture_words(shape: &serde_json::Value, key: &str) -> Vec<String> {
    shape[key]
        .as_array()
        .unwrap_or_else(|| panic!("fixture key {key} must be an array"))
        .iter()
        .map(|word| word.as_str().expect("fixture words are strings").to_owned())
        .collect()
}

/// GET /api/admin/estates against `dispatcher`; returns the `hosted` array.
fn admin_estates_hosted(dispatcher: Dispatcher) -> Vec<serde_json::Value> {
    let (status, body) = round_trip_get_with("/api/admin/estates", dispatcher);
    assert_eq!(status, 200, "GET /api/admin/estates must answer 200");
    let listing: serde_json::Value = serde_json::from_slice(&body).expect("the listing must be JSON");
    listing["hosted"]
        .as_array()
        .expect("the listing must carry a hosted array")
        .clone()
}

/// Asserts `entry[field]` is a string that appears in `vocabulary`.
fn assert_in_vocabulary(entry: &serde_json::Value, field: &str, vocabulary: &[String]) {
    let value = entry[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} must be a string: {entry}"));
    assert!(
        vocabulary.iter().any(|word| word == value),
        "{field} {value:?} is outside the fixture vocabulary {vocabulary:?}: {entry}"
    );
}

/// Asserts every entry has exactly the fixture's entry keys, the fixture's kind,
/// and backend, mountState and dutyState values drawn from the fixture's
/// vocabularies.
fn assert_entries_match_shape(hosted: &[serde_json::Value], shape: &serde_json::Value) {
    assert!(!hosted.is_empty(), "the listing must name at least the default estate");
    let entry_keys: BTreeSet<String> = fixture_words(shape, "entryKeys").into_iter().collect();
    let backends = fixture_words(shape, "backends");
    let mount_states = fixture_words(shape, "mountStates");
    let duty_states = fixture_words(shape, "dutyStates");
    for entry in hosted {
        let keys: BTreeSet<String> = entry
            .as_object()
            .expect("each hosted entry is a JSON object")
            .keys()
            .cloned()
            .collect();
        assert_eq!(keys, entry_keys, "an entry must have exactly the fixture entryKeys: {entry}");
        assert_eq!(entry["kind"].as_str(), shape["kind"].as_str(), "every entry is a GLK estate: {entry}");
        assert_in_vocabulary(entry, "backend", &backends);
        assert_in_vocabulary(entry, "mountState", &mount_states);
        assert_in_vocabulary(entry, "dutyState", &duty_states);
    }
}

/// One default estate and one transient mount in one registry. The default is
/// served by a `Caller` host and the mount by a `Host` host. Nothing is started.
struct MountedServe {
    registry: EstateRegistry,
    default_host: EstateHost,
    mount_host: EstateHost,
    // Declared last, so the hosts (which write under these directories) drop first.
    _pools: (ScratchDir, ScratchDir),
}

fn mounted_serve() -> MountedServe {
    let registry = EstateRegistry::new_inmemory();
    let mount = registry
        .open_mount(RuntimeEstate::InMemory { opening: EstateOpening::TRANSIENT })
        .expect("a transient in-memory mount must open into the shared coordinator");
    let (default_pool, default_config) = hermetic_config(EstateHostOwnership::Caller);
    let (mount_pool, mount_config) = hermetic_config(EstateHostOwnership::Host);
    let default_host = EstateHost::new(registry.default.clone(), default_config);
    let mount_host = EstateHost::new(mount, mount_config);
    MountedServe { registry, default_host, mount_host, _pools: (default_pool, mount_pool) }
}

/// Every entry has exactly the fixture's entry keys, and with no host in the
/// roster each estate is `unhosted`. A dispatcher-registered extra is listed,
/// and it is unhosted, because no EstateHost serves it.
#[test]
fn http_get_admin_estates_entries_have_fixture_keys_and_unhosted_duty_without_hosts() {
    let shape = admin_estates_shape();
    let mut registry = EstateRegistry::new_inmemory();
    let default_id = registry.default.estate_id.to_string();
    let extra_id = registry.register_inmemory("admin-estates-unhosted-extra").to_string();
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "0.1.0", "test", None);

    let hosted = admin_estates_hosted(dispatcher);

    assert_entries_match_shape(&hosted, &shape);
    assert_eq!(hosted.len(), 2, "the default and the registered extra are the listed estates: {hosted:?}");
    assert_eq!(hosted[0]["estateUUID"].as_str(), Some(default_id.as_str()), "the default estate is listed first");
    assert_eq!(hosted[1]["estateUUID"].as_str(), Some(extra_id.as_str()), "the registered extra follows the default");
    for entry in &hosted {
        assert_eq!(entry["dutyState"].as_str(), Some("unhosted"), "no EstateHost serves this estate: {entry}");
    }
}

/// A started `Caller` host for the default and a started `Host` host for a
/// transient mount: the mount is listed after the default, and both report
/// `running` and `mounted`.
#[test]
fn http_get_admin_estates_lists_a_started_mount_host_as_running() {
    let shape = admin_estates_shape();
    let mut serve = mounted_serve();
    serve.default_host.start().expect("the default host must start");
    serve.mount_host.start().expect("the mount host must start");
    let default_id = serve.registry.default.estate_id.to_string();
    let mount_id = serve.mount_host.estate_id().to_string();
    let dispatcher = Dispatcher::new(serve.registry.clone(), "ARIA_MCP_Rust", "0.1.0", "test", None)
        .with_estate_hosts(vec![serve.default_host.status(), serve.mount_host.status()]);

    let hosted = admin_estates_hosted(dispatcher);

    assert_entries_match_shape(&hosted, &shape);
    assert_eq!(hosted.len(), 2, "the default and the mount are the listed estates: {hosted:?}");
    assert_eq!(hosted[0]["estateUUID"].as_str(), Some(default_id.as_str()), "the default estate is listed first");
    assert_eq!(hosted[1]["estateUUID"].as_str(), Some(mount_id.as_str()), "the mount is listed after the default");
    for entry in &hosted {
        assert_eq!(entry["dutyState"].as_str(), Some("running"), "a started host reports running: {entry}");
        assert_eq!(entry["mountState"].as_str(), Some("mounted"), "an open estate reports mounted: {entry}");
    }
    assert_eq!(hosted[1]["backend"].as_str(), Some("InMemory"), "the transient mount runs in memory");
}

/// Once the mount host has stopped, its estate is closed and the mount stays
/// listed: `closed` backend and mount state, `stopped` duty state. The default
/// host is still running. The dispatcher is built from statuses taken before the
/// stop, so the stop must show through them.
#[test]
fn http_get_admin_estates_lists_a_stopped_mount_host_as_closed_and_stopped() {
    let shape = admin_estates_shape();
    let mut serve = mounted_serve();
    serve.default_host.start().expect("the default host must start");
    serve.mount_host.start().expect("the mount host must start");
    let default_id = serve.registry.default.estate_id.to_string();
    let mount_id = serve.mount_host.estate_id().to_string();
    let statuses = vec![serve.default_host.status(), serve.mount_host.status()];
    let registry = serve.registry.clone();

    let report = serve.mount_host.stop();
    assert!(report.closed, "a host stop must close the mount it owns: {report:?}");

    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "0.1.0", "test", None)
        .with_estate_hosts(statuses);
    let hosted = admin_estates_hosted(dispatcher);

    assert_entries_match_shape(&hosted, &shape);
    assert_eq!(hosted.len(), 2, "the default and the stopped mount are the listed estates: {hosted:?}");
    assert_eq!(hosted[0]["estateUUID"].as_str(), Some(default_id.as_str()), "the default estate is listed first");
    assert_eq!(hosted[0]["dutyState"].as_str(), Some("running"), "the default host is still running");
    let mount = &hosted[1];
    assert_eq!(mount["estateUUID"].as_str(), Some(mount_id.as_str()), "the stopped mount stays listed");
    assert_eq!(mount["backend"].as_str(), Some("closed"), "a closed estate reports the closed backend: {mount}");
    assert_eq!(mount["mountState"].as_str(), Some("closed"), "a closed estate reports the closed mount state: {mount}");
    assert_eq!(mount["dutyState"].as_str(), Some("stopped"), "a stopped host reports stopped: {mount}");
}

/// Every value a listing carries is in the fixture vocabularies. A started
/// default host reports `running`, and a mount host that was never started
/// reports `notStarted` while its open estate is `mounted`. A live roster reaches
/// these two duty states without a stop, so this test covers them.
#[test]
fn http_get_admin_estates_values_stay_inside_the_fixture_vocabularies() {
    let shape = admin_estates_shape();
    let mut serve = mounted_serve();
    serve.default_host.start().expect("the default host must start");
    // The mount host is deliberately left unstarted.
    let dispatcher = Dispatcher::new(serve.registry.clone(), "ARIA_MCP_Rust", "0.1.0", "test", None)
        .with_estate_hosts(vec![serve.default_host.status(), serve.mount_host.status()]);

    let hosted = admin_estates_hosted(dispatcher);

    assert_entries_match_shape(&hosted, &shape);
    let duty_states: Vec<&str> = hosted.iter().filter_map(|entry| entry["dutyState"].as_str()).collect();
    assert_eq!(
        duty_states,
        vec!["running", "notStarted"],
        "the default runs and the unstarted mount is notStarted"
    );
    assert_eq!(hosted[1]["mountState"].as_str(), Some("mounted"), "the unstarted mount's estate is still open");
}

/// A quiesced estate is still open, so its listed mount state is `quiesced`, not
/// `mounted`. The listing reads the mount state from the coordinator on each
/// request, so the change shows with no host in the roster.
#[test]
fn http_get_admin_estates_reports_a_quiesced_estate_as_quiesced() {
    let shape = admin_estates_shape();
    let registry = EstateRegistry::new_inmemory();
    let default_id = registry.default.estate_id.to_string();
    registry
        .coord
        .lock()
        .unwrap()
        .quiesce(&registry.default.handle)
        .expect("the default estate must quiesce");
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "0.1.0", "test", None);

    let hosted = admin_estates_hosted(dispatcher);

    assert_entries_match_shape(&hosted, &shape);
    assert_eq!(hosted.len(), 1, "the default is the only listed estate: {hosted:?}");
    assert_eq!(hosted[0]["estateUUID"].as_str(), Some(default_id.as_str()));
    assert_eq!(hosted[0]["mountState"].as_str(), Some("quiesced"), "a quiesced estate is still open: {}", hosted[0]);
    assert_eq!(hosted[0]["backend"].as_str(), Some("InMemory"), "the open estate keeps its backend label");
}

/// The default is listed first even when an extra's UUID text sorts before the
/// default's, and the extras follow in ascending UUID order. Extras are registered
/// until one sorts before the default, so the default-first rule is what places
/// the default ahead of it.
#[test]
fn http_get_admin_estates_lists_the_default_first_and_the_rest_in_uuid_order() {
    let shape = admin_estates_shape();
    // Every id is a random v4 UUID. Adding extras against a default that drew low
    // rarely helps, so each attempt redraws the default with a fresh registry and
    // three extras. An attempt has no extra below the default with probability
    // 1/4, so 32 attempts all miss with probability 4^-32.
    let (registry, default_id, extras) = (0..32)
        .map(|_| {
            let mut registry = EstateRegistry::new_inmemory();
            let default_id = registry.default.estate_id.to_string();
            let extras: Vec<String> =
                (0..3).map(|_| registry.register_inmemory("admin-estates-order-extra").to_string()).collect();
            (registry, default_id, extras)
        })
        .find(|(_, default_id, extras)| extras.iter().any(|id| id.as_str() < default_id.as_str()))
        .expect("no extra sorted before the default in 32 registries of three extras");
    let dispatcher = Dispatcher::new(registry, "ARIA_MCP_Rust", "0.1.0", "test", None);

    let hosted = admin_estates_hosted(dispatcher);

    assert_entries_match_shape(&hosted, &shape);
    assert_eq!(hosted.len(), extras.len() + 1, "the default and every extra are listed: {hosted:?}");
    assert_eq!(hosted[0]["estateUUID"].as_str(), Some(default_id.as_str()), "the default is listed first");
    let listed: Vec<&str> = hosted[1..].iter().filter_map(|entry| entry["estateUUID"].as_str()).collect();
    let mut expected = extras.clone();
    expected.sort();
    let expected: Vec<&str> = expected.iter().map(String::as_str).collect();
    assert_eq!(listed, expected, "the extras follow in ascending UUID order");
}

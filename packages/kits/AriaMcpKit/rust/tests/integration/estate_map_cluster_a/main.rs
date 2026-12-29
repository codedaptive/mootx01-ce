extern crate sqlcipher;

#[path = "../../estate_map_cluster_a_support.rs"]
mod estate_map_cluster_a_support;

use std::collections::BTreeMap;

use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use serving_lib::JsonValue;
use estate_map_cluster_a_support::{args, is_success, selected_data, ScratchDir, SelectedV2Session};
use locus_kit::adjectives::State;

#[test]
fn estate_map_counts_only_cluster_a_and_matches_status() {
    let scratch = ScratchDir::new("estate-map-cluster-a");
    let path = scratch.join("estate.sqlite").to_string_lossy().into_owned();
    let registry = EstateRegistry::new_sqlite_with(&path, "estate-map-test", EstateOpening::TRANSIENT, persistence_kit::EstateEncryptionConfig::plaintext())
        .expect("open the file-backed estate");
    let session = SelectedV2Session::new(registry);

    let mut ids = Vec::new();
    for content in [
        "The first current observation.",
        "The second current observation.",
        "The observation to supersede.",
        "The observation to reject.",
    ] {
        let reply = session.call("moot_file_memory", &args![
            "content" => content,
            "subject" => content,
            "location" => "wing/room",
            "sensitivity" => "normal",
            "impatient" => true,
        ]).expect("file dispatches");
        assert!(is_success(&reply), "filing: {reply}");
        ids.push(selected_data(&reply)["memory_id"].as_str().expect("filing returns id").to_owned());
    }
    // The filing reply names no room (R-370), so the placement is read back.
    let placements: Vec<_> = ids.iter().map(|id| {
        let got = session.call("moot_memory_get", &args!["memory_id" => id.as_str()]).expect("get dispatches");
        assert!(is_success(&got), "get: {got}");
        selected_data(&got)["memories"][0]["placement"].clone()
    }).collect();
    assert!(placements[0]["wing"].is_string() && placements[0]["room"].is_string(), "the read names the placement: {placements:?}");
    assert!(placements.iter().all(|placement| placement == &placements[0]), "all memories share one room: {placements:?}");
    let placement = placements[0].clone();

    for (id, mutations, state) in [
        (&ids[2], &["supersede"][..], State::Superseded),
        (&ids[3], &["contest", "reject"][..], State::Rejected),
    ] {
        for mutation in mutations {
            let reply = session.call("moot_update_memory", &args![
                "memory_id" => id.as_str(), "mutation" => *mutation,
            ]).expect("mutation dispatches");
            assert!(is_success(&reply), "{mutation}: {reply}");
        }
        let drawer = session.default.store.get_drawer(id)
            .expect("read state").expect("drawer exists");
        assert_eq!(State::from_raw(drawer.adjective_bitmap & 63), state, "seeded state");
    }

    let map = session.call("moot_estate_map", &args![]).expect("map dispatches");
    assert!(is_success(&map), "map: {map}");
    let status = session.call("moot_estate_status", &args![]).expect("status dispatches");
    assert!(is_success(&status), "status: {status}");
    let wings = selected_data(&map)["wings"].as_array().expect("map wings");
    let wing = wings.iter().find(|wing| wing["name"] == placement["wing"])
        .expect("filed wing appears in map");
    let room = wing["rooms"].as_array().expect("wing rooms").iter()
        .find(|room| room["name"] == placement["room"])
        .expect("filed room appears in map");
    assert_eq!(room["memory_count"], 2, "only the two current memories count");
    let total: u64 = wings.iter().flat_map(|wing| wing["rooms"].as_array().expect("wing rooms"))
        .map(|room| room["memory_count"].as_u64().expect("room memory count"))
        .sum();
    assert_eq!(total, selected_data(&status)["memory_count"].as_u64().expect("status memory count"));
}

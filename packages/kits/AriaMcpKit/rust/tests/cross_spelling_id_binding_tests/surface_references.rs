// codechi:test rit
//! References the surface writes (tunnel endpoints, fact sources) carry the
//! drawer's stored spelling.

use std::collections::BTreeMap;

use serving_lib::JsonValue;

use super::support::*;

#[test]
fn link_memories_writes_the_stored_spelling_of_both_endpoints() {
    let session = session();
    let seed = file_seed(&session);
    let stored_a = plant_swift_drawer(&session, &seed, A, "link source");
    let stored_b = plant_swift_drawer(&session, &seed, B, "link target");

    let result = session
        .call("moot_link_memories", &args!["from_id" => A, "to_id" => B, "relationship" => "elaborates"])
        .expect("link_memories must dispatch");
    assert!(is_success(&result), "link of two Swift-spelled drawers must succeed: {result}");
    let tunnel_id = data(&result)["tunnel_id"].as_str().expect("tunnel_id").to_owned();
    let tunnel = [tunnel_id.clone(), tunnel_id.to_uppercase()]
        .iter()
        .find_map(|id| session.default.store.get_tunnel(id).expect("read tunnel"))
        .expect("the linked tunnel is stored");
    assert_eq!(tunnel.source_drawer_id.as_deref(), Some(stored_a.as_str()), "source endpoint spelling");
    assert_eq!(tunnel.target_drawer_id.as_deref(), Some(stored_b.as_str()), "target endpoint spelling");
}

#[test]
fn file_fact_records_the_source_in_its_stored_spelling() {
    let session = session();
    let seed = file_seed(&session);
    let stored = plant_swift_drawer(&session, &seed, A, "fact source");

    let result = session
        .call(
            "moot_file_fact",
            &args![
                "subject" => "CrossSpellingSubject",
                "predicate" => "worksAt",
                "object" => "Acme",
                "source_memory_id" => A
            ],
        )
        .expect("file_fact must dispatch");
    assert!(is_success(&result), "file_fact sourced from a Swift-spelled drawer must succeed: {result}");
    let facts = session.default.store.all_kg_facts().expect("read facts");
    let fact = facts
        .iter()
        .find(|f| f.subject == "CrossSpellingSubject")
        .expect("the filed fact is stored");
    assert_eq!(fact.source_drawer_id, stored, "the fact's source must carry the stored spelling");
}

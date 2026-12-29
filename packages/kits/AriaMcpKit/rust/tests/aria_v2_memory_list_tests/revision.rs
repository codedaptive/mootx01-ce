// codechi:test rit
//! The page revision matches the shared Swift vector and keeps projection nulls.

use std::sync::{Arc, Mutex};

use aria_mcp::v2::memory_list::{
    MemoryListAuthorization, MemoryListFilter, MemoryListRequest, MemoryListService,
    MemoryListSnapshot, MemoryListSnapshotRow,
};
use serde_json::Value;

use super::support::{uuid, Provider, SharedProvider, NOW, SHARED_EVENT_TIME};

#[test]
fn revision_matches_shared_swift_vector_and_preserves_projection_nulls() {
    let fixture: Value = serde_json::from_str(include_str!("../../../Tests/Conformance/aria_v2_memory_list_revision_vectors.json")).unwrap();
    let material = &fixture["revision_material"];
    let authorization = material["authorization"].as_object().unwrap();
    let mut rows = Vec::new();
    for source in material["rows"].as_array().unwrap() {
        let projection = source["projection"].as_object().unwrap().clone();
        rows.push(MemoryListSnapshotRow {
            memory_id: uuid(source["memory_id"].as_str().unwrap()),
            event_time: SHARED_EVENT_TIME,
            ancestry_ids: source["ancestry_ids"].as_array().unwrap().iter().map(|id| uuid(id.as_str().unwrap())).collect(),
            ancestry_names: source["ancestry_names"].as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_owned()).collect(),
            eligibility_state: source["eligibility"].as_str().unwrap().to_owned(),
            visibility_state: source["visibility"].as_str().unwrap().to_owned(),
            projection,
        });
    }
    let provider = Arc::new(Provider {
        authorization: Mutex::new(MemoryListAuthorization {
            caller_binding: authorization["caller_binding"].as_str().unwrap().to_owned(),
            context_id: authorization["context_id"].as_str().unwrap().to_owned(),
            policy_version: authorization["policy_version"].as_str().unwrap().to_owned(),
        }),
        snapshot: Mutex::new(MemoryListSnapshot {
            estate_id: uuid(material["estate_id"].as_str().unwrap()),
            authorization_generation: authorization["authorization_generation"].as_str().unwrap().to_owned(),
            drawer_rows: rows.len(), node_rows: 2, serialized_row_bytes: 512, rows,
        }),
    });
    let request = MemoryListRequest {
        estate_id: None, wing: material["scope"]["wing"].as_str().unwrap().to_owned(), room: None,
        filter: Some(MemoryListFilter::MissingSubject), limit: 200, cursor: None,
    };
    let page = MemoryListService::new(SharedProvider(Arc::clone(&provider)), uuid(material["estate_id"].as_str().unwrap()))
        .list(request, NOW).unwrap();
    assert_eq!(page.revision, fixture["expected_sha256"].as_str().unwrap());
    // The test-local fixture's projection() helper (support.rs lines 69-76) explicitly
    // inserts "subject" and "provenance" as Value::Null when the argument is None — so
    // the keys are genuinely present here and null. The production builder
    // (public_projection in v2/memory_list_snapshot_provider/public_projection.rs) OMITS absent fields rather
    // than nulling them; the two shapes are deliberately different and correct for their
    // respective builders. (The revision test loads its rows from the fixture JSON, which
    // also carries explicit nulls for these fields.)
    assert!(page.memories[0].contains_key("subject"), "test-local fixture emits subject key even when null");
    assert!(page.memories[0]["subject"].is_null(), "test-local fixture sets subject null when no subject provided");
    assert!(page.memories[1].contains_key("provenance"), "test-local fixture emits provenance key even when null");
    assert!(page.memories[1]["provenance"].is_null(), "test-local fixture sets provenance null when no provenance provided");
    assert_eq!(page.memories[1]["context"], "planning");
}

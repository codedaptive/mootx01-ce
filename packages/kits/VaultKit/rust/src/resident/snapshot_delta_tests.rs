// codechi:test zut
use std::collections::HashMap;
use crate::resident::snapshot_delta::SnapshotDelta;
use serde::Deserialize;

#[derive(Deserialize)]
struct Vectors { cases: Vec<Case> }
#[derive(Deserialize)]
struct Case {
    name: String,
    previous: HashMap<String, i64>,
    current: HashMap<String, i64>,
    changed: Vec<String>,
    deleted: Vec<String>,
}

#[test]
fn snapshot_delta_matches_shared_vectors() {
    let data = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../Tests/VaultKitTests/Fixtures/resident/snapshot_delta.json"));
    let vectors: Vectors = serde_json::from_str(data).unwrap();
    for case in vectors.cases {
        let result = SnapshotDelta::between(&case.previous, &case.current);
        assert_eq!(result.changed, case.changed, "{}: changed", case.name);
        assert_eq!(result.deleted, case.deleted, "{}: deleted", case.name);
    }
}

#[test]
fn changed_and_deleted_paths_are_sorted() {
    let previous = HashMap::from([(String::from("z-old"), 1), (String::from("a-old"), 1), (String::from("m-edit"), 1)]);
    let current = HashMap::from([(String::from("z-new"), 2), (String::from("a-new"), 2), (String::from("m-edit"), 2)]);
    let result = SnapshotDelta::between(&previous, &current);
    assert_eq!(result.changed, ["a-new", "m-edit", "z-new"]);
    assert_eq!(result.deleted, ["a-old", "z-old"]);
}

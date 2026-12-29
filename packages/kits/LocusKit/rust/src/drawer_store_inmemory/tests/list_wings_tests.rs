// codechi:test rit
//! The summary surface (wings, rooms, taxonomy) and text dates through the PersistenceKit codec.
use super::*;

// -----------------------------------------------------------------
// Summary surface
// -----------------------------------------------------------------

#[test]
fn list_wings_and_list_rooms() {
    let store = open_store();
    let d1 = sample_drawer_with_nodes(&store, "d1", "w1", "k", "a");
    let d2 = sample_drawer_with_nodes(&store, "d2", "w1", "study", "b");
    let d3 = sample_drawer_with_nodes(&store, "d3", "w2", "lab", "c");
    store.add_drawer(&d1, NOW).unwrap();
    store.add_drawer(&d2, NOW).unwrap();
    store.add_drawer(&d3, NOW).unwrap();
    let wings = store.list_wings().unwrap();
    assert_eq!(wings.len(), 2);
    assert_eq!(wings[0].name, "w1");
    assert_eq!(wings[0].drawer_count, 2);
    assert_eq!(wings[0].room_count, 2);
    let rooms = store.list_rooms(Some("w1")).unwrap();
    assert_eq!(rooms.len(), 2);
    assert_eq!(rooms[0].name, "k");
    assert_eq!(rooms[1].name, "study");
    let all_rooms = store.list_rooms(None).unwrap();
    assert_eq!(all_rooms.len(), 3);
}

#[test]
fn taxonomy_equals_list_wings_for_now() {
    let store = open_store();
    let d1 = sample_drawer_with_nodes(&store, "d1", "w1", "k", "a");
    store.add_drawer(&d1, NOW).unwrap();
    assert_eq!(store.taxonomy().unwrap(), store.list_wings().unwrap());
}

// -----------------------------------------------------------------
// Text dates through the PersistenceKit codec (LOCUSKIT_SPEC I-7)
// -----------------------------------------------------------------

/// The shared fixture PersistenceKit/Tests/Conformance/timestamp_text_edges.tsv
/// through LocusKit's own paths: a store opened at each instant writes
/// the fixture text as its manifest `created_at` and reads it back to the
/// same millisecond, and a native recall timestamp re-renders as the same
/// text. A reader-only row is stored as manifest text and read back to its
/// millisecond.
#[test]
fn timestamp_text_edges_fixture_through_manifest_and_recall_dates() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../PersistenceKit/Tests/Conformance/timestamp_text_edges.tsv"
    );
    let fixture = std::fs::read_to_string(path).expect("shared fixture");
    let mut rows = 0;
    for line in fixture.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let (millis, text, label) = (f[0].parse::<i64>().expect("millis"), f[1], f[2]);
        let store = InMemoryDrawerStore::new(millis, None).expect("store");
        // A reader-only row (fourth column `read`) is external text no
        // writer prints: store it as the manifest text and read it back,
        // floored to its millisecond (PERSISTENCEKIT_SPEC I-3).
        if f.get(3) == Some(&"read") {
            store.set_meta(ManifestKey::CreatedAt.as_str(), text).expect("set created_at");
            assert_eq!(store.read_manifest().expect("manifest").created_at, millis, "{label}: read back");
            rows += 1;
            continue;
        }
        let stored = store
            .storage()
            .row_store()
            .query(T_MANIFEST, None, &[], None, None)
            .expect("manifest rows")
            .into_iter()
            .find(|r| string_value_of(r.get("key")) == ManifestKey::CreatedAt.as_str())
            .map(|r| string_value_of(r.get("value")))
            .expect("created_at row");
        assert_eq!(stored, text, "{label}: manifest text");
        assert_eq!(store.read_manifest().expect("manifest").created_at, millis, "{label}: read back");
        assert_eq!(recalled_at_string(Some(&TypedValue::Timestamp(millis))), text, "{label}: recall date");
        rows += 1;
    }
    assert_eq!(rows, 22);
}

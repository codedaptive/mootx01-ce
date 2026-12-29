// codechi:test zit
use super::support::{assert_fail_loud, FakeStore};
use crate::drawer_store::DrawerStore;

#[test]
fn get_learned_reference_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.get_learned_reference("lr-id"), "get_learned_reference");
}

#[test]
fn learned_references_from_source_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(
        s.learned_references_from_source("cat-id"),
        "learned_references_from_source",
    );
}

#[test]
fn get_source_catalog_entry_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(
        s.get_source_catalog_entry("sce-id"),
        "get_source_catalog_entry",
    );
}

#[test]
fn source_catalog_entry_for_handle_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(
        s.source_catalog_entry_for_handle("handle"),
        "source_catalog_entry_for_handle",
    );
}

#[test]
fn get_diary_entry_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.get_diary_entry("de-id"), "get_diary_entry");
}

#[test]
fn read_diary_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.read_diary("agent", 10), "read_diary");
}

#[test]
fn read_diary_in_wing_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(
        s.read_diary_in_wing("agent", "wing-a", 10),
        "read_diary_in_wing",
    );
}

#[test]
fn get_recall_trace_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.get_recall_trace("rt-id"), "get_recall_trace");
}

#[test]
fn recall_trace_since_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(
        s.recall_trace_since("2024-01-01T00:00:00.000Z"),
        "recall_trace_since",
    );
}

#[test]
fn recent_recall_traces_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(
        s.recent_recall_traces("2024-01-01T00:00:00.000Z", "2024-12-31T00:00:00.000Z"),
        "recent_recall_traces",
    );
}

#[test]
fn count_recall_traces_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.count_recall_traces(), "count_recall_traces");
}

#[test]
fn count_drawer_rows_default_fails_loud() {
    // The DrawerStore trait's default impl for count_drawer_rows must return
    // DatabaseUnavailable rather than silently returning 0. A silent zero
    // would mask a bricked corpus as an empty one, defeating the vault-export
    // fail-loud check.
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.count_drawer_rows(), "count_drawer_rows");
}

#[test]
fn audit_events_for_row_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.audit_events_for_row("row-id"), "audit_events_for_row");
}

#[test]
fn list_wings_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.list_wings(), "list_wings");
}

#[test]
fn list_rooms_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.list_rooms(None), "list_rooms");
}

#[test]
fn all_proposals_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.all_proposals(), "all_proposals");
}

#[test]
fn all_associations_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.all_associations(), "all_associations");
}

#[test]
fn all_learned_references_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.all_learned_references(), "all_learned_references");
}

#[test]
fn all_kg_facts_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.all_kg_facts(), "all_kg_facts");
}

#[test]
fn all_diary_entries_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(s.all_diary_entries(), "all_diary_entries");
}

#[test]
fn fingerprints_captured_in_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(
        s.fingerprints_captured_in(0, 9_999_999_999),
        "fingerprints_captured_in",
    );
}

#[test]
fn fingerprint_bit_series_default_fails_loud() {
    let s = FakeStore::new("v1.0", "11111111-1111-1111-1111-111111111111");
    assert_fail_loud(
        s.fingerprint_bit_series(0, 86400, 7, 9_999_999_999),
        "fingerprint_bit_series",
    );
}

// `room_level_fingerprints` is a REQUIRED trait method with no default (SDK
// ruling): a backend that omits it fails to COMPILE.

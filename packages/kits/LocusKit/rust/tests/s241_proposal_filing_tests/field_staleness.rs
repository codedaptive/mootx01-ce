// codechi:test rit
//! Covered field changes make the proposal stale; excluded ones still file.

use persistence_kit::types::TypedValue;
use uuid::Uuid;
use super::support::{NOW, BACKENDS, open, request_for, request_from, contradiction_tunnels, describe, set_drawer_column};

/// Changes after analysis, as (name, on source, column, value), for each covered field.
fn covered_changes() -> Vec<(&'static str, bool, &'static str, TypedValue)> {
    vec![
        ("content", true, "content", TypedValue::Text("changed after analysis".to_owned())),
        ("subject", false, "subject", TypedValue::Text("a subject set after analysis".to_owned())),
        ("added_by", true, "addedBy", TypedValue::Text("someone-else".to_owned())),
        ("event_time", true, "eventTime", TypedValue::Timestamp(NOW + 7)),
        ("filed_at", false, "filedAt", TypedValue::Timestamp(NOW + 9)),
        ("adjective_bitmap", true, "adjectiveBitmap", TypedValue::Bitmap(1 << 48)),
        ("operational_bitmap", false, "operationalBitmap", TypedValue::Bitmap(1 << 50)),
        ("tombstoned_at", false, "tombstonedAt", TypedValue::Timestamp(NOW + 9)),
    ]
}

/// Changes outside the digest's material, as (name, on source, column, value).
fn excluded_changes() -> Vec<(&'static str, bool, &'static str, TypedValue)> {
    vec![
        ("embedding_model", true, "embeddingModelID", TypedValue::Text("another-model".to_owned())),
        ("provenance", true, "provenance", TypedValue::Bitmap(1 << 4)),
        ("lineage", false, "lineageID", TypedValue::Text(Uuid::new_v4().to_string())),
        ("udc_code", true, "udcCode", TypedValue::Text("999.9".to_owned())),
        ("udc_facets", false, "udcFacets", TypedValue::Text("facet".to_owned())),
        ("wikidata_qid", true, "wikidataQID", TypedValue::Text("Q42".to_owned())),
        ("ssc_facts", false, "ssc_facts", TypedValue::Text("{}".to_owned())),
        ("source_file", true, "sourceFile", TypedValue::Text("notes.md".to_owned())),
        ("chunk_index", false, "chunkIndex", TypedValue::Int(4)),
        ("removed_by_batch", true, "removedByBatch", TypedValue::Text("batch-7".to_owned())),
        ("subject_pipeline_version", false, "subject_pipeline_version", TypedValue::Text("pipeline-2".to_owned())),
        ("subject_at", true, "subject_at", TypedValue::Timestamp(NOW + 3)),
    ]
}

/// Changes made after analysis make the proposal stale, for every covered field of either
/// drawer, and nothing is written.
#[test]
fn stale_after_each_covered_field_change() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        for (name, on_source, column, value) in covered_changes() {
            let fixture = open(backend);
            let candidate = request_for(&fixture, "evidence-1");
            set_drawer_column(&fixture, on_source, column, value);
            let outcome = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
            if describe(&outcome) != "stale" {
                failures.push(format!("{backend:?} {name}: a change after analysis is stale, got {}", describe(&outcome)));
            }
            if !contradiction_tunnels(&fixture).is_empty() {
                failures.push(format!("{backend:?} {name}: nothing is written"));
            }
        }
    }
    // The stored id and the parent room are covered too. A missing or inactive row is also
    // stale, so each retained request is paired with a request from the edited row, which must
    // file: the row is found and active, and the retained request's staleness is the digest.
    for backend in BACKENDS {
        let retained_fixture = open(backend);
        let retained = request_for(&retained_fixture, "evidence-1");
        let upper = retained_fixture.source.id.to_uppercase();
        set_drawer_column(&retained_fixture, true, "id", TypedValue::Text(upper.clone()));
        let answer = retained_fixture.store.atomic_file_conflict_proposal(&retained, NOW + 1).unwrap();
        if describe(&answer) != "stale" {
            failures.push(format!("{backend:?} id case: a case-only edit of the stored id is stale, got {}", describe(&answer)));
        }
        if !contradiction_tunnels(&retained_fixture).is_empty() {
            failures.push(format!("{backend:?} id case: a stale filing writes nothing"));
        }

        let found_fixture = open(backend);
        let mut edited = found_fixture.source.clone();
        edited.id = found_fixture.source.id.to_uppercase();
        set_drawer_column(&found_fixture, true, "id", TypedValue::Text(edited.id.clone()));
        let mut found = request_from(&edited, &found_fixture.target, "evidence-1");
        found.source_drawer_id = found_fixture.source.id.clone();
        let answer = found_fixture.store.atomic_file_conflict_proposal(&found, NOW + 1).unwrap();
        if describe(&answer) != "created" {
            failures.push(format!("{backend:?} id case: the lowercase spelling finds the edited row, got {}", describe(&answer)));
        }

        let moved_fixture = open(backend);
        let retained = request_for(&moved_fixture, "evidence-1");
        set_drawer_column(&moved_fixture, true, "parent_node_id", TypedValue::Text(moved_fixture.other_room.clone()));
        let answer = moved_fixture.store.atomic_file_conflict_proposal(&retained, NOW + 1).unwrap();
        if describe(&answer) != "stale" {
            failures.push(format!("{backend:?} parent_node_id: a moved parent is stale, got {}", describe(&answer)));
        }
        if !contradiction_tunnels(&moved_fixture).is_empty() {
            failures.push(format!("{backend:?} parent_node_id: a stale filing writes nothing"));
        }

        let active_fixture = open(backend);
        let mut moved = active_fixture.source.clone();
        moved.parent_node_id = active_fixture.other_room.clone();
        set_drawer_column(&active_fixture, true, "parent_node_id", TypedValue::Text(moved.parent_node_id.clone()));
        let answer = active_fixture.store.atomic_file_conflict_proposal(&request_from(&moved, &active_fixture.target, "evidence-1"), NOW + 1).unwrap();
        if describe(&answer) != "created" {
            failures.push(format!("{backend:?} parent_node_id: the other room is active and files, got {}", describe(&answer)));
        }
    }
    assert!(failures.is_empty(), "covered-field staleness mismatches:\n{}", failures.join("\n"));
}

/// Fields outside the digest's material are not covered, so changing them still files.
#[test]
fn created_after_each_excluded_field_change() {
    let mut failures = Vec::new();
    for backend in BACKENDS {
        for (name, on_source, column, value) in excluded_changes() {
            let fixture = open(backend);
            let candidate = request_for(&fixture, "evidence-1");
            set_drawer_column(&fixture, on_source, column, value);
            let outcome = fixture.store.atomic_file_conflict_proposal(&candidate, NOW + 1).unwrap();
            if describe(&outcome) != "created" {
                failures.push(format!("{backend:?} {name}: an uncovered field does not stale the proposal, got {}", describe(&outcome)));
            }
        }
    }
    assert!(failures.is_empty(), "excluded-field mismatches:\n{}", failures.join("\n"));
}

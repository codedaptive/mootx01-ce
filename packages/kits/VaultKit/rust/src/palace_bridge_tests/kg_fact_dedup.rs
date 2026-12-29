// codechi:test rit
//! Knowledge-graph fact dedup on import and re-import. Past 150 lines: one of its six tests
//! writes its own KG fixture tables.

use std::sync::Arc;

use genius_locus_kit::EncodeSpeed;
use rusqlite::OpenFlags;

use super::support::{fixture_palace_root, open_estate, NOW};
use crate::mem_palace_chroma_adapter::KNOWLEDGE_GRAPH_RELATIVE_PATH;
use crate::palace_bridge::{dedup_anchor, PalaceBridge};
use crate::test_support::TempPath;

#[test]
fn cand042_foreign_anchor_fact_rejected() {
    let (coordinator, handle) = open_estate();

    let palace_root = fixture_palace_root();
    PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    let kg_facts_before = coordinator.lock().unwrap().recall_kg_facts(&handle).unwrap();
    let count_before = kg_facts_before.len();

    let synthetic_palace_guard = TempPath::dir("synthetic-palace");
    let synthetic_palace = synthetic_palace_guard.path();
    let kg_path = synthetic_palace.join(KNOWLEDGE_GRAPH_RELATIVE_PATH);

    {
        let conn = persistence_kit::sqlite_open_v2(&kg_path, OpenFlags::default())
            .expect("SQLite initialization must succeed")
            .expect("open kg fixture");
        conn.execute_batch(
            "CREATE TABLE triples (
                id TEXT PRIMARY KEY,
                subject TEXT NOT NULL DEFAULT '',
                predicate TEXT NOT NULL DEFAULT '',
                object TEXT NOT NULL DEFAULT '',
                valid_from TEXT,
                valid_to TEXT,
                confidence REAL,
                source_drawer_id TEXT NOT NULL DEFAULT ''
            );
            INSERT INTO triples (id, subject, predicate, object, source_drawer_id)
            VALUES ('t-foreign', 'alien:subject', 'alien:predicate', 'alien:object',
                    'totally-foreign-drawer-id-not-in-estate');
            CREATE TABLE entities (
                id TEXT PRIMARY KEY,
                name TEXT,
                type TEXT,
                properties TEXT,
                created_at TEXT
            );",
        )
        .unwrap();
    }

    let second = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(
            synthetic_palace,
            &handle,
            NOW,
            None,
            EncodeSpeed::Foreground,
        )
        .unwrap();
    let kg_facts_after = coordinator.lock().unwrap().recall_kg_facts(&handle).unwrap();

    assert!(
        second.items_skipped >= 1,
        "CAND-042: foreign-anchor KG fact must be rejected (items_skipped >= 1), \
         got items_skipped={}",
        second.items_skipped
    );
    // The KG fact count must not grow.
    assert_eq!(
        kg_facts_after.len(),
        count_before,
        "CAND-042: foreign-anchor KG fact must not land in the estate \
         (count_before={} count_after={})",
        count_before,
        kg_facts_after.len()
    );
}

#[test]
fn current_shape_reads_the_foreign_key() {
    let mut fact = locus_kit::kg_fact::KGFact::new("f1".into(), "fleet".into(), "works_with".into(), "skippy".into(), "local".into(), 0);
    fact.foreign_source_key = "drawer_alpha_0001".into();
    fact.foreign_record_id = "t_fleet_0001".into();
    assert_eq!(dedup_anchor(&fact), "drawer_alpha_0001");
}

#[test]
fn key_in_source_drawer_id_yields_the_identical_anchor() {
    let fact = locus_kit::kg_fact::KGFact::new("f1".into(), "fleet".into(), "works_with".into(), "skippy".into(), "drawer_alpha_0001".into(), 0);
    assert_eq!(dedup_anchor(&fact), "drawer_alpha_0001");
}

#[test]
fn local_fact_still_compares_on_its_drawer_id() {
    let fact = locus_kit::kg_fact::KGFact::new("f1".into(), "fleet".into(), "works_with".into(), "skippy".into(), "6E7F1A2B-local-drawer".into(), 0);
    assert_eq!(dedup_anchor(&fact), "6E7F1A2B-local-drawer");
}

#[test]
fn sourceless_fact_anchors_on_empty_string() {
    for record_id in ["", "t_fleet_0001"] {
        let mut fact = locus_kit::kg_fact::KGFact::new("f1".into(), "fleet".into(), "works_with".into(), "skippy".into(), "".into(), 0);
        fact.foreign_record_id = record_id.into();
        assert_eq!(dedup_anchor(&fact), "", "record id {record_id:?}");
    }
}

/// Re-importing an identical KG fact does not create a duplicate.
#[test]
fn cand049_kg_fact_deduplication_on_reimport() {
    let palace_root = fixture_palace_root();
    let (coordinator, handle) = open_estate();

    let first = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    let count_after_first = coordinator.lock().unwrap().recall_kg_facts(&handle).unwrap().len();

    let second = PalaceBridge::new(Arc::clone(&coordinator))
        .import_palace(&palace_root, &handle, NOW, None, EncodeSpeed::Foreground)
        .unwrap();
    let count_after_second = coordinator.lock().unwrap().recall_kg_facts(&handle).unwrap().len();

    assert!(
        first.fdc_unclassified > 0,
        "CAND-049: fixture must produce at least one KG fact on first import, \
         got fdc_unclassified={}",
        first.fdc_unclassified
    );
    // Second import must report at least one skipped (the duplicate facts).
    assert!(
        second.items_skipped > 0,
        "CAND-049: re-import should skip duplicate KG facts, got items_skipped={}",
        second.items_skipped
    );
    // KG fact count must not grow on re-import.
    assert_eq!(
        count_after_second,
        count_after_first,
        "CAND-049: re-import must not duplicate KG facts \
         (after_first={} after_second={})",
        count_after_first,
        count_after_second
    );
}

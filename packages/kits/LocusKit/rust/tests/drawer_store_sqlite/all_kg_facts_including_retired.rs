// codechi:test zit
//! `all_kg_facts_including_retired` on the SQLite backend.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::kg_fact::KGFact;

use super::support::{NOW, TempDb, open_sqlite, tid};

// ---------------------------------------------------------------------------
// all_kg_facts_including_retired on the SQLite concrete backend
// ---------------------------------------------------------------------------
//
// The SQLite concrete backend overrides this with a real implementation, not
// the trait default. These tests verify the concrete backend returns the stored
// facts, so production reads do not fall through to an empty default.

/// SQLite concrete store — empty estate returns empty vec, not an error.
/// A genuinely-empty estate is a valid state distinct from a missing impl.
#[test]
fn finding3_sqlite_all_kg_facts_including_retired_empty_estate() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let result = store.all_kg_facts_including_retired().unwrap();
    assert!(result.is_empty(), "empty estate should return empty vec on SQLite");
}

/// SQLite concrete store — active facts appear in the timeline.
#[test]
fn finding3_sqlite_all_kg_facts_including_retired_sees_active_facts() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let f = KGFact::new(
        tid("f1"),
        "alice".to_string(),
        "livesIn".to_string(),
        "berlin".to_string(),
        tid("d1"),
        NOW,
    );
    store.add_kg_fact(&f).unwrap();
    let rows = store.all_kg_facts_including_retired().unwrap();
    assert_eq!(rows.len(), 1, "active fact must appear in timeline (SQLite)");
    assert_eq!(rows[0].subject, "alice");
}

/// SQLite concrete store — retired (withdrawn) facts appear in the timeline
/// but NOT in the active-only `all_kg_facts()` scan.
#[test]
fn finding3_sqlite_all_kg_facts_including_retired_sees_retired_facts() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let f = KGFact::new(
        tid("f2"),
        "bob".to_string(),
        "worksAt".to_string(),
        "acme".to_string(),
        tid("d2"),
        NOW,
    );
    store.add_kg_fact(&f).unwrap();
    store.withdraw_kg_fact(&tid("f2"), "test-actor", None, NOW + 1).unwrap();

    // Active-only scan must not include the retired fact.
    let active = store.all_kg_facts().unwrap();
    assert!(active.is_empty(), "withdrawn fact must not appear in active-only scan (SQLite)");

    // Full timeline must include it.
    let timeline = store.all_kg_facts_including_retired().unwrap();
    assert_eq!(timeline.len(), 1, "withdrawn fact must appear in timeline (SQLite)");
    assert_eq!(timeline[0].subject, "bob");
}

/// SQLite concrete store — results survive disk round-trip (reopen).
/// Pins that the SQLite backend actually persists kg_facts, so timeline
/// results are not ephemeral in-process artifacts.
#[test]
fn finding3_sqlite_all_kg_facts_including_retired_survives_reopen() {
    let db = TempDb::new();
    {
        let store = open_sqlite(db.path());
        let f_active = KGFact::new(
            tid("fa"),
            "carol".to_string(),
            "knows".to_string(),
            "dave".to_string(),
            tid("d3"),
            NOW,
        );
        let f_retired = KGFact::new(
            tid("fr"),
            "eve".to_string(),
            "uses".to_string(),
            "tool".to_string(),
            tid("d4"),
            NOW + 1,
        );
        store.add_kg_fact(&f_active).unwrap();
        store.add_kg_fact(&f_retired).unwrap();
        store.withdraw_kg_fact(&tid("fr"), "test-actor", None, NOW + 2).unwrap();
        // Drop store — flushes WAL-mode SQLite.
    }
    // Reopen from same path.
    let store2 = open_sqlite(db.path());
    let timeline = store2.all_kg_facts_including_retired().unwrap();
    assert_eq!(
        timeline.len(),
        2,
        "both active and retired facts must survive disk round-trip"
    );
}

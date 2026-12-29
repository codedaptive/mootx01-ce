// codechi:test zit
//! all_kg_facts_including_retired on the in-memory store.
use super::*;

// ----------------------------------------------------------------
// Force-tests: all_kg_facts_including_retired (math-provenance gate)
// ----------------------------------------------------------------
//
// These guard the trait default, which must fail loud on stores that
// do not override the method; concrete production stores (InMemory here,
// SQLite in tests/drawer_store_sqlite/all_kg_facts_including_retired.rs) must return real results.

/// Concrete store — empty estate returns empty vec (not an error).
/// A genuinely-empty estate is a valid state that is NOT a missing impl.
#[test]
fn all_kg_facts_including_retired_empty_estate_returns_empty_vec() {
    let store = open_store();
    let result = store.all_kg_facts_including_retired().unwrap();
    assert!(result.is_empty(), "empty estate should return empty vec");
}

/// Concrete store — active facts are visible in the timeline.
/// Regression guard: the real impl must see active facts.
#[test]
fn all_kg_facts_including_retired_includes_active_facts() {
    let store = open_store();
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
    assert_eq!(rows.len(), 1, "active fact must appear in timeline");
    assert_eq!(rows[0].subject, "alice");
}

/// Concrete store — retired (withdrawn) facts are visible in the
/// timeline even though they are excluded from `all_kg_facts()`.
/// This is the specific contract of the timeline path.
#[test]
fn all_kg_facts_including_retired_includes_retired_facts() {
    let store = open_store();
    let f = KGFact::new(
        tid("f2"),
        "bob".to_string(),
        "worksAt".to_string(),
        "acme".to_string(),
        tid("d2"),
        NOW,
    );
    store.add_kg_fact(&f).unwrap();
    // Retire the fact: transitions state to Withdrawn (≥ 7).
    store.withdraw_kg_fact(&tid("f2"), "test-actor", None, NOW + 1).unwrap();

    // all_kg_facts (active-only) must NOT see it.
    let active = store.all_kg_facts().unwrap();
    assert!(active.is_empty(), "withdrawn fact must not appear in active-only scan");

    // all_kg_facts_including_retired (full timeline) MUST see it.
    let timeline = store.all_kg_facts_including_retired().unwrap();
    assert_eq!(timeline.len(), 1, "withdrawn fact must appear in timeline");
    assert_eq!(timeline[0].subject, "bob");
}

/// Concrete store — mixed estate (one active + one retired) returns
/// both rows from the timeline, preserving filed_at ascending order.
#[test]
fn all_kg_facts_including_retired_returns_active_and_retired_ordered() {
    let store = open_store();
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

    let timeline = store.all_kg_facts_including_retired().unwrap();
    assert_eq!(timeline.len(), 2, "timeline must include both active and retired");
    // filed_at ascending: f_active (NOW) before f_retired (NOW+1).
    assert_eq!(timeline[0].subject, "carol");
    assert_eq!(timeline[1].subject, "eve");
}

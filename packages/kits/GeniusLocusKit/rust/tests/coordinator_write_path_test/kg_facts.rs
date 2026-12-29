// codechi:test zit
// add_kg_fact and withdraw_kg_fact: recall after add, distinct ids, active
// recall after withdraw, and the refusals for an unknown id or handle.

use genius_locus_kit::{EstateCoordinator, VerbDispatchError, VerbError};

use super::support::{anchor_drawer, open_one, unregistered_handle, NOW};

// MARK: - add_kg_fact

/// A newly added kg-fact appears in recall_kg_facts (raw state 0, RowState Cluster A).
#[test]
fn add_kg_fact_appears_in_recall() {
    let (coord, handle) = open_one();
    let anchor = anchor_drawer(&coord, &handle);
    let fact = coord
        .add_kg_fact(&handle, "Alice", "knows", "Bob", &anchor.id, NOW)
        .expect("add_kg_fact");
    assert!(!fact.id.is_empty(), "id must be a non-empty UUID string");
    assert_eq!(fact.subject, "Alice");
    assert_eq!(fact.predicate, "knows");
    assert_eq!(fact.object, "Bob");
    assert_eq!(fact.source_drawer_id, anchor.id);
    assert_eq!(fact.filed_at, NOW);
    // The fact inherits its source drawer's adjective bitmap verbatim.
    assert_eq!(
        fact.adjective_bitmap, anchor.adjective_bitmap,
        "fact must carry the source drawer's adjective bitmap"
    );

    let facts = coord.recall_kg_facts(&handle).expect("recall");
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].id, fact.id);
}

/// Each add_kg_fact call allocates a distinct UUID.
#[test]
fn add_kg_fact_ids_are_unique() {
    let (coord, handle) = open_one();
    let src = anchor_drawer(&coord, &handle).id;
    let f1 = coord
        .add_kg_fact(&handle, "A", "p", "B", &src, NOW)
        .expect("add 1");
    let f2 = coord
        .add_kg_fact(&handle, "C", "q", "D", &src, NOW)
        .expect("add 2");
    assert_ne!(f1.id, f2.id);
}

/// add_kg_fact on an unknown handle returns EstateNotOpen.
#[test]
fn add_kg_fact_unknown_handle_returns_estate_not_open() {
    let coord = EstateCoordinator::new();
    let bad_handle = unregistered_handle();
    let err = coord
        .add_kg_fact(&bad_handle, "A", "p", "B", "", NOW)
        .unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::EstateNotOpen { .. }),
        "got {err:?}"
    );
}

// MARK: - withdraw_kg_fact

/// A withdrawn kg-fact (declared Cluster B, raw 18) is excluded from
/// active recall, which admits only typed Cluster-A states.
#[test]
fn withdraw_kg_fact_excluded_from_active_recall() {
    let (coord, handle) = open_one();
    let src = anchor_drawer(&coord, &handle).id;
    let fact = coord
        .add_kg_fact(&handle, "A", "p", "B", &src, NOW)
        .expect("add");
    coord.withdraw_kg_fact(&handle, &fact.id, "test-actor", None, NOW).expect("withdraw");

    let facts = coord.recall_kg_facts(&handle).expect("recall");
    assert!(
        facts.is_empty(),
        "withdrawn fact must not appear in active recall"
    );
}

/// Withdrawing a non-existent id returns an InvalidContent error.
#[test]
fn withdraw_kg_fact_unknown_id_returns_error() {
    let (coord, handle) = open_one();
    let err = coord
        .withdraw_kg_fact(&handle, "no-such-id", "test-actor", None, NOW)
        .unwrap_err();
    assert!(
        matches!(
            err,
            VerbDispatchError::Verb(VerbError::UnderlyingEstateFailure { .. })
        ),
        "got {err:?}"
    );
}

/// withdraw_kg_fact on an unknown handle returns EstateNotOpen.
#[test]
fn withdraw_kg_fact_unknown_handle_returns_estate_not_open() {
    let coord = EstateCoordinator::new();
    let bad_handle = unregistered_handle();
    let err = coord
        .withdraw_kg_fact(&bad_handle, "id", "test-actor", None, NOW)
        .unwrap_err();
    assert!(
        matches!(err, VerbDispatchError::EstateNotOpen { .. }),
        "got {err:?}"
    );
}

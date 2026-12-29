// codechi:test rit
//! The KG-fact active filter equals RowState Cluster-A.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::kg_fact::KGFact;

use super::support::{NOW, TempDb, open_sqlite, tid};

// ---------------------------------------------------------------------------
// KG-active filter == RowState Cluster-A (single-source-of-truth gate)
//
// The KG-fact "active" filter (all_kg_facts / kg_facts_for_drawer) must derive
// "active" from the declared Cluster-A raws (0-3, `declared_state_raws`), not
// from a raw threshold.
// These run against the SQLite-backed store, so they exercise the real SQL
// storage predicate — proving the persisted filter and the automaton agree.
// ---------------------------------------------------------------------------

/// File one fact in every defined RowState; the active set returned by
/// `all_kg_facts()` must be EXACTLY the RowState Cluster-A states
/// {active, pending, contested, accepted}. Every retired B/C state is excluded.
#[test]
fn all_kg_facts_active_set_equals_cluster_a() {
    use substrate_types::RowState;
    let db = TempDb::new();
    let store = open_sqlite(db.path());

    let defined = [
        RowState::Active,
        RowState::Pending,
        RowState::Contested,
        RowState::Accepted,
        RowState::Superseded,
        RowState::Decayed,
        RowState::Withdrawn,
        RowState::Expired,
        RowState::Rejected,
        RowState::Tombstoned,
    ];
    for (i, state) in defined.iter().enumerate() {
        let raw = *state as u8;
        let mut f = KGFact::new(
            tid(&format!("f-{raw}")),
            format!("s-{raw}"),
            "rel".to_string(),
            "obj".to_string(),
            tid("d1"),
            NOW + i as i64,
        );
        // bits 0–5 of adjective_bitmap carry the raw RowState.
        f.adjective_bitmap = raw as i64;
        store.add_kg_fact(&f).unwrap();
    }

    let active: std::collections::HashSet<String> =
        store.all_kg_facts().unwrap().into_iter().map(|f| f.subject).collect();

    // Active set is exactly Cluster-A {active=0, pending=1, contested=2, accepted=3}.
    let expected: std::collections::HashSet<String> =
        ["s-0", "s-1", "s-2", "s-3"].iter().map(|s| s.to_string()).collect();
    assert_eq!(active, expected, "active set must equal RowState Cluster-A");

    // Per-state membership must match the automaton for every defined raw.
    for state in defined {
        let raw = state as u8;
        let present = active.contains(&format!("s-{raw}"));
        assert_eq!(
            present,
            state.is_active_cluster(),
            "state {state:?} (raw {raw}) active-membership must match Cluster-A"
        );
    }
}

/// The per-drawer active filter and the estate-wide active filter agree on
/// the same data — both derive from RowState Cluster-A.
#[test]
fn kg_facts_for_drawer_and_all_kg_facts_agree() {
    use substrate_types::RowState;
    let db = TempDb::new();
    let store = open_sqlite(db.path());

    let defined = [
        RowState::Active,
        RowState::Pending,
        RowState::Contested,
        RowState::Accepted,
        RowState::Superseded,
        RowState::Decayed,
        RowState::Withdrawn,
        RowState::Expired,
        RowState::Rejected,
        RowState::Tombstoned,
    ];
    for (i, state) in defined.iter().enumerate() {
        let raw = *state as u8;
        let mut f = KGFact::new(
            tid(&format!("f-{raw}")),
            format!("s-{raw}"),
            "rel".to_string(),
            "obj".to_string(),
            tid("d1"),
            NOW + i as i64,
        );
        f.adjective_bitmap = raw as i64;
        store.add_kg_fact(&f).unwrap();
    }

    let per_drawer: std::collections::HashSet<String> = store
        .kg_facts_for_drawer(&tid("d1"))
        .unwrap()
        .into_iter()
        .map(|f| f.subject)
        .collect();
    let estate: std::collections::HashSet<String> =
        store.all_kg_facts().unwrap().into_iter().map(|f| f.subject).collect();

    assert_eq!(per_drawer, estate, "per-drawer and estate active filters must agree");
    let expected: std::collections::HashSet<String> =
        ["s-0", "s-1", "s-2", "s-3"].iter().map(|s| s.to_string()).collect();
    assert_eq!(per_drawer, expected);
}

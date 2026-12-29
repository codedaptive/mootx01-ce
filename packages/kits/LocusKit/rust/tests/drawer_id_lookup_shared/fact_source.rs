// codechi:test rit
//! Fact source reads and writes across spellings.

use locus_kit::adjectives::AdjectiveSensitivity;
use locus_kit::kg_fact::KGFact;
use persistence_kit::row_key_derivation::deterministic_row_key;

use super::support::{NOW, VECTOR_LOWER, VECTOR_UPPER, each_backend, lookup, plant_with, kg_fact, tid};

fn fact_ids(facts: &[KGFact]) -> Vec<String> {
    facts.iter().map(|f| f.id.clone()).collect()
}

// MARK: - 7. Fact source reads and writes

/// `kgFacts(forDrawerID:)` finds facts whose source is stored in the other spelling, keeps the
/// stored source text, and matches fact ids exactly. The Swift `kgFacts(sourceDrawerIDEq:)` leg has
/// no public Rust read to mirror, so it is not repeated here.
#[test]
fn fact_source_reads_match_other_spelling() {
    each_backend("fact_source_reads_match_other_spelling", |backend| {
        let h = lookup(backend);
        let fact_id = tid("fact-source-reads");
        h.store.add_kg_fact(&kg_fact(&fact_id, VECTOR_LOWER)).expect("add fact");
        let by_drawer = h.store.kg_facts_for_drawer(VECTOR_UPPER).unwrap_or_default();
        assert_eq!(fact_ids(&by_drawer), vec![fact_id.clone()],
                   "{backend:?}: the upper drawer finds the lowercase-sourced fact");
        assert_eq!(by_drawer.first().map(|f| f.source_drawer_id.as_str()), Some(VECTOR_LOWER),
                   "{backend:?}: the source is returned as stored");
        let stored = h.store.kg_facts_for_drawer(VECTOR_LOWER).unwrap_or_default();
        assert_eq!(fact_ids(&stored), vec![fact_id], "{backend:?}: the stored spelling still finds the fact");
    });
}

/// Withdrawing a fact whose source is stored in the other spelling anchors its audit event to the
/// source drawer's lattice.
#[test]
fn fact_source_anchor_follows_other_spelling_on_withdraw() {
    each_backend("fact_source_anchor_follows_other_spelling_on_withdraw", |backend| {
        let h = lookup(backend);
        plant_with(&h, VECTOR_UPPER, "note", AdjectiveSensitivity::Normal, "5", Some("Q1"));
        let fact_id = tid("fact-anchor");
        h.store.add_kg_fact(&kg_fact(&fact_id, VECTOR_LOWER)).expect("add fact");
        let withdrawn = h.store.withdraw_kg_fact(&fact_id, "test", None, NOW + 50_000);
        assert!(withdrawn.is_ok(), "{backend:?}: the withdrawal succeeds");
        let events = h.store.audit_events_for_row(&deterministic_row_key(&fact_id).to_string()).unwrap_or_default();
        let anchor = substrate_lib::verbs::LatticeAnchor::udc_qid("5", "Q1");
        assert_eq!(events.last().map(|e| &e.after_lattice_anchor), Some(&anchor),
                   "{backend:?}: the withdrawal anchors to the other-spelling source drawer's lattice");
    });
}

/// Fact ids stay exact: a fact stored in one spelling is not withdrawn or accepted by the other.
#[test]
fn fact_id_stays_exact_on_withdraw_and_accept() {
    each_backend("fact_id_stays_exact_on_withdraw_and_accept", |backend| {
        let h = lookup(backend);
        h.store.add_kg_fact(&kg_fact(VECTOR_UPPER, "")).expect("add fact");
        assert!(h.store.withdraw_kg_fact(VECTOR_LOWER, "test", None, NOW).is_err(),
                "{backend:?}: withdraw by the other spelling is refused");
        assert!(h.store.accept_kg_fact(VECTOR_LOWER, "test", NOW).is_err(),
                "{backend:?}: accept by the other spelling is refused");
    });
}

use std::sync::atomic::Ordering;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use persistence_kit::{Column, StoragePredicate, TypedValue};
use super::bound_fact_support::digest;
use super::filter_accepted_fact_derivations_fixture::{Fixture, oracle};

#[test]
fn filter_statement_count_does_not_grow_per_fact() {
    let fixture = Fixture::new();
    fixture.accept("work");
    let facts: Vec<_> = (0..20).map(|i| {
        let fact = fixture.fact(&format!("count-{i}"));
        fixture.bind(&fact, "work");
        fact
    }).collect();
    let mut counts = Vec::new();
    for n in [5, 20] {
        fixture.counter.calls.store(0, Ordering::SeqCst);
        let visible = FactDerivationBindingStore::filter_accepted_fact_derivations(&fixture.counter, &*fixture.store, facts[..n].to_vec()).unwrap();
        counts.push(fixture.counter.calls.load(Ordering::SeqCst));
        assert_eq!(visible.len(), n);
    }
    assert_eq!(counts[0], counts[1], "statement counts at N=5 and 4N=20: {counts:?}");
}

#[test]
fn filter_statement_count_with_source_calls_once_per_work_digest() {
    let fixture = Fixture::new();
    let source = fixture.source(&["even", "odd"]);
    assert!(fixture.store.install_fact_derivation_acceptance_source(Some(source.clone())));
    let facts: Vec<_> = (0..20).map(|i| {
        let fact = fixture.fact(&format!("source-{i}"));
        fixture.bind(&fact, if i % 2 == 0 { "even" } else { "odd" });
        fact
    }).collect();
    let mut counts = Vec::new();
    let mut pointers = Vec::new();
    for n in [5, 20] {
        fixture.counter.calls.store(0, Ordering::SeqCst);
        source.calls.store(0, Ordering::SeqCst);
        let visible = FactDerivationBindingStore::filter_accepted_fact_derivations(&fixture.counter, &*fixture.store, facts[..n].to_vec()).unwrap();
        counts.push(fixture.counter.calls.load(Ordering::SeqCst));
        pointers.push(source.calls.load(Ordering::SeqCst));
        assert_eq!(visible.len(), n);
    }
    assert_eq!(counts[0], counts[1], "statement counts at N=5 and 4N=20: {counts:?}; pointer calls: {pointers:?}");
    assert_eq!(pointers, [2, 2]);
}

#[test]
fn filter_matches_per_fact_oracle_on_mixed_fixture() {
    for with_source in [false, true] {
        let fixture = Fixture::new();
        let legacy = fixture.fact("legacy");
        let marked = fixture.fact("marked");
        fixture.set("kg_facts", &marked.id, "derivation_result_id", TypedValue::Text("orphan".into()));
        let accepted = fixture.fact("accepted");
        fixture.bind(&accepted, "accepted-work");
        fixture.accept("accepted-work");
        let mut other_spelling = fixture.fact("other-spelling");
        fixture.bind(&other_spelling, "accepted-work");
        other_spelling.source_drawer_id = other_spelling.source_drawer_id.to_uppercase();
        assert_ne!(other_spelling.source_drawer_id, fixture.source_id);
        fixture.set("kg_facts", &other_spelling.id, "sourceDrawerID", TypedValue::Text(other_spelling.source_drawer_id.clone()));
        let mismatch = fixture.fact("marker-mismatch");
        fixture.bind(&mismatch, "marker-failed-work");
        fixture.set("kg_facts", &mismatch.id, "derivation_result_id", TypedValue::Text("wrong".into()));
        let mut stale = fixture.fact("stale");
        fixture.bind(&stale, "digest-failed-work");
        stale.source_digest = "stale".into();
        fixture.set("kg_facts", &stale.id, "sourceDigest", TypedValue::Text(stale.source_digest.clone()));
        let missing_pointer = fixture.fact("missing-pointer");
        fixture.bind(&missing_pointer, "missing-work");
        let wrong_pointer = fixture.fact("wrong-pointer");
        fixture.bind(&wrong_pointer, "accepted-work");
        fixture.set("fact_derivation_bindings", &wrong_pointer.id, "source_revision_digest", TypedValue::Text("wrong".into()));
        let missing_drawer = fixture.gone_fact();
        let missing_row = fixture.fact("missing-row");
        fixture.bind(&missing_row, "accepted-work");
        fixture.delete("kg_facts", &missing_row.id);
        let facts = vec![other_spelling, marked, accepted.clone(), mismatch, stale, missing_pointer, wrong_pointer, missing_drawer, missing_row, legacy, accepted];
        let source = fixture.source(&["accepted-work"]);
        if with_source { assert!(fixture.store.install_fact_derivation_acceptance_source(Some(source.clone()))); }
        let expected = oracle(fixture.storage.as_ref(), &*fixture.store, if with_source { Some(source.as_ref()) } else { None }, facts.clone()).unwrap();
        source.asked.lock().unwrap().clear();
        let actual = FactDerivationBindingStore::filter_accepted_fact_derivations(&fixture.counter, &*fixture.store, facts).unwrap();
        if with_source { assert_eq!(*source.asked.lock().unwrap(), ["accepted-work", "missing-work"]); }
        let ids = |facts: &[locus_kit::kg_fact::KGFact]| facts.iter().map(|f| f.id.clone()).collect::<Vec<_>>();
        assert_eq!(actual, expected, "with_source={with_source}");
        assert_eq!(ids(&actual), ["r305-other-spelling", "r305-accepted", "r305-legacy", "r305-accepted"], "with_source={with_source}");
    }
}

#[test]
fn filter_prefers_the_exact_source_drawer_spelling() {
    for with_source in [false, true] {
        let fixture = Fixture::new();
        let mut upper = fixture.fact("upper-source");
        let mut lower = fixture.fact("lower-source");
        fixture.bind(&upper, "work");
        fixture.bind(&lower, "work");
        fixture.accept("work");
        let lower_id = fixture.source_id.to_lowercase();
        let upper_id = fixture.source_id.to_uppercase();
        assert_ne!(upper_id, lower_id);
        assert_eq!(fixture.source_id, lower_id);
        let rows = fixture.storage.row_store();
        let mut copy = rows.query("drawers", Some(&StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(lower_id.clone()))), &[], Some(1), None).unwrap().remove(0).values;
        copy.insert("id".into(), TypedValue::Text(upper_id.clone()));
        copy.insert("content".into(), TypedValue::Text("upper source".into()));
        rows.insert("drawers", copy).unwrap();
        upper.source_drawer_id = upper_id;
        lower.source_drawer_id = lower_id;
        upper.source_digest = digest("upper source");
        lower.source_digest = upper.source_digest.clone();
        for fact in [&upper, &lower] {
            fixture.set("kg_facts", &fact.id, "sourceDrawerID", TypedValue::Text(fact.source_drawer_id.clone()));
            fixture.set("kg_facts", &fact.id, "sourceDigest", TypedValue::Text(fact.source_digest.clone()));
        }
        let source = fixture.source(&["work"]);
        if with_source { assert!(fixture.store.install_fact_derivation_acceptance_source(Some(source.clone()))); }
        let facts = vec![upper, lower];
        let expected = oracle(fixture.storage.as_ref(), &*fixture.store, if with_source { Some(source.as_ref()) } else { None }, facts.clone()).unwrap();
        let actual = FactDerivationBindingStore::filter_accepted_fact_derivations(&fixture.counter, &*fixture.store, facts).unwrap();
        assert_eq!(actual, expected, "with_source={with_source}");
        assert_eq!(actual.iter().map(|fact| fact.id.as_str()).collect::<Vec<_>>(), ["r305-upper-source"], "with_source={with_source}");
    }
}

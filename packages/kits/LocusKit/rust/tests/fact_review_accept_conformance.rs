// codechi:test zit
//! Shared fact-review accept vectors, also run by the Swift twin
//! `Tests/LocusKitTests/FactReviewAcceptConformanceTests.swift`.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::kg_fact::KGFact;
use serde_json::Value;

/// Accept clears the provisional bit and preserves every other operational bit.
#[test]
fn accept_clears_bit_fifteen_and_nothing_else() {
    let vector: Value = serde_json::from_str(include_str!("../../Tests/Conformance/fact_review_accept_v1.json"))
        .expect("shared fact review accept vector");
    let store = InMemoryDrawerStore::new(0, None).unwrap();
    for (index, case) in vector["accept"].as_array().unwrap().iter().enumerate() {
        let id = format!("review-{index}");
        let mut fact = KGFact::new(id.clone(), "s".into(), "p".into(), "o".into(), String::new(), 0);
        fact.operational_bitmap = case["before"].as_i64().unwrap();
        store.add_kg_fact(&fact).unwrap();
        // Insert masks bit 14 off; restore it through the index duty's API.
        if fact.operational_bitmap & KGFact::FACT_VECTORS_INDEXED_FLAG != 0 {
            store.set_fact_vectors_indexed(&id, true).unwrap();
        }
        store.accept_kg_fact(&id, "reviewer", 1).unwrap();
        assert_eq!(store.get_kg_fact(&id).unwrap().unwrap().operational_bitmap,
            case["after"].as_i64().unwrap(), "{case}");
    }
}

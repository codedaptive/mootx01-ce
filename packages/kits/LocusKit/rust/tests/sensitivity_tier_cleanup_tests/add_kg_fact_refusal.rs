// codechi:test zit
//! The public `add_kg_fact` refuses undeclared access values, naming the
//! field and no value, and files every tier.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::kg_fact::KGFact;
use uuid::Uuid;

const NOW: i64 = 1_790_000_000;

#[test]
fn add_kg_fact_refuses_undeclared_access_naming_no_value_and_files_the_tiers() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let source = Uuid::new_v4().to_string();
    // (adjective, the field the refusal names)
    let refused: [(i64, &str); 6] = [
        (8 << 6, "sensitivity"), (17 << 6, "sensitivity"), (50 << 6, "sensitivity"),
        (7 << 18, "trust"), (63 << 18, "trust"),
        // Secret (48) with public exportability (32): I-22.
        (48 << 6 | 32 << 12, "I-22"),
    ];
    for (adjective, field) in refused {
        let id = Uuid::new_v4().to_string();
        let mut fact = KGFact::new(id.clone(), "Jacke".into(), "works at".into(), "Kohler".into(), source.clone(), NOW);
        fact.adjective_bitmap = adjective;
        match store.add_kg_fact(&fact) {
            Err(LocusKitError::InvalidContent(detail)) => {
                assert!(detail.contains("adjectiveBitmap") && detail.contains(field), "{adjective}: names the field");
                assert!(!detail.contains(&adjective.to_string()) && !detail.contains(&((adjective >> 6) & 63).to_string()),
                    "{adjective}: names no value");
            }
            other => panic!("{adjective}: {other:?}"),
        }
        assert!(store.get_kg_fact(&id).unwrap().is_none(), "{adjective}: nothing written");
    }
    for tier in [0i64, 16, 32, 48] {
        let id = Uuid::new_v4().to_string();
        let mut fact = KGFact::new(id.clone(), "Jacke".into(), "works at".into(), "Kohler".into(), source.clone(), NOW);
        // Trust 6 (ambient), the least trusted declared raw.
        fact.adjective_bitmap = tier << 6 | 6 << 18;
        store.add_kg_fact(&fact).unwrap();
        assert_eq!(store.get_kg_fact(&id).unwrap().unwrap().adjective_bitmap, tier << 6 | 6 << 18);
    }
}

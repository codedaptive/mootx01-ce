// codechi:test zit
//! The estate's pass-throughs reach the store.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;

use super::support::{NOW, fact};

#[test]
fn estate_pass_throughs_reach_the_store() {
    // The Estate wrapper forwards all five reads/writes unchanged.
    let store = std::sync::Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    store.add_kg_fact(&fact("e1", 0)).unwrap();
    let estate = locus_kit::estate::Estate::open(
        store,
        locus_kit::estate_types::OwnerCredentials::new("owner"),
    )
    .expect("estate");
    assert_eq!(estate.count_fact_vector_debt().unwrap(), 1);
    assert_eq!(estate.fact_vector_debt_batch(10, None).unwrap().len(), 1);
    assert_eq!(estate.set_fact_vectors_indexed("e1", true).unwrap(), 1);
    assert_eq!(estate.count_fact_vector_debt().unwrap(), 0);
    assert!(estate.retired_fact_vector_holders(10, None).unwrap().is_empty());
    assert_eq!(estate.count_retired_fact_vector_holders().unwrap(), 0);
}

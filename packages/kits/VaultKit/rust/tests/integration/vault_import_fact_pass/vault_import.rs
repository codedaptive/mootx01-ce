use std::{collections::HashSet, sync::{Arc, Mutex}};

use genius_locus_kit::EncodeSpeed;
use locus_kit::kg_fact::KGFact;
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;
use vault_kit::{DrawerMapping, ObsidianAdapter, VaultBridge};

use super::support::{estate_with_an_owed_fact, import, one_note_vault, NOW};

#[test]
fn a_vault_import_pays_owed_facts() {
    let (coord, handle) = estate_with_an_owed_fact(Arc::new(
        InMemoryStorage::with_estate(Uuid::new_v4()),
    ));
    let coord = Arc::new(Mutex::new(coord));
    let vault = one_note_vault("first");

    import(&coord, &handle, vault.path());

    let coord = coord.lock().unwrap();
    let estate = coord.estate_for(&handle).unwrap();
    assert_eq!(estate.count_fact_vector_debt().unwrap(), 0, "the import tail paid the owed fact");
    let fact = estate
        .all_kg_facts_including_retired()
        .unwrap()
        .into_iter()
        .find(|f| f.id == "fact-owed")
        .expect("fact row");
    assert!(fact.is_fact_vectors_indexed());
}

#[test]
fn an_unchanged_reimport_still_pays_owed_facts() {
    let (coord, handle) = estate_with_an_owed_fact(Arc::new(
        InMemoryStorage::with_estate(Uuid::new_v4()),
    ));
    let coord = Arc::new(Mutex::new(coord));
    let vault = one_note_vault("reimport");
    import(&coord, &handle, vault.path());
    coord
        .lock()
        .unwrap()
        .estate_for(&handle)
        .unwrap()
        .add_kg_fact(&KGFact::new(
            "fact-owed-2".to_string(),
            "gamma".to_string(),
            "is".to_string(),
            "delta".to_string(),
            String::new(),
            NOW,
        ))
        .expect("file fact");
    assert_eq!(coord.lock().unwrap().estate_for(&handle).unwrap().count_fact_vector_debt().unwrap(), 1);

    import(&coord, &handle, vault.path());

    assert_eq!(coord.lock().unwrap().estate_for(&handle).unwrap().count_fact_vector_debt().unwrap(), 0);
}

#[test]
fn a_reconcile_import_leaves_owed_facts_unpaid() {
    let (coord, handle) = estate_with_an_owed_fact(Arc::new(
        InMemoryStorage::with_estate(Uuid::new_v4()),
    ));
    let coord = Arc::new(Mutex::new(coord));
    let vault = one_note_vault("reconcile");
    let all_paths = HashSet::from(["Notes/Alpha.md".to_string()]);

    let (report, _) = VaultBridge::new(Arc::clone(&coord), Box::new(ObsidianAdapter::new()), DrawerMapping::default())
        .import_vault_reconciling(vault.path(), &all_paths, &HashSet::new(), &handle, NOW, None, EncodeSpeed::Foreground)
        .expect("reconcile import");

    assert_eq!(coord.lock().unwrap().estate_for(&handle).unwrap().count_fact_vector_debt().unwrap(), 1);
    assert_eq!(report.drawers_written, 1);
    assert_eq!(report.enqueued_for_encode, 1);
}

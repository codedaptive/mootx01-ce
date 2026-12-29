// codechi:test zit
//! The registry's record of template bits: the union of every row, kept across upsert, and its refusals.

use std::collections::BTreeMap;

use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};

use super::support::*;

fn registry() -> FactExtractorModelStore {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    FactExtractorModelStore::new(store.storage().unwrap())
}

fn row(recipe: &str) -> FactExtractorModelRow {
    FactExtractorModelRow { recipe_id: recipe.into(), provider_id: "p".into(), model_id: "m".into(),
        model_version: "1".into(), schema_version: "s".into(), extractor_kind: "specializedModel".into(),
        maximum_input_characters: 100, maximum_facts_per_source: 4, state_bitmap: 0 }
}

fn bits(pairs: &[(&str, i64)]) -> BTreeMap<String, i64> {
    pairs.iter().map(|(t, b)| (t.to_string(), *b)).collect()
}

#[test]
fn recorded_template_bits_are_the_union_of_every_row_and_survive_upsert() {
    let store = registry();
    assert!(store.recorded_template_bits().unwrap().is_empty());
    store.upsert(&row("a")).unwrap();
    store.upsert(&row("b")).unwrap();
    store.record_template_bits("a", &bits(&[("age", 0), ("birthday", 2)])).unwrap();
    store.record_template_bits("b", &bits(&[("age", 0), ("health", 29)])).unwrap();
    assert_eq!(store.recorded_template_bits().unwrap(), bits(&[("age", 0), ("birthday", 2), ("health", 29)]));
    // Re-registering a recipe keeps its record.
    store.upsert(&row("a")).unwrap();
    store.activate("a").unwrap();
    assert_eq!(store.recorded_template_bits().unwrap().get("birthday"), Some(&2));
    // A later library that drops a template keeps its bit on record for the same recipe.
    store.record_template_bits("a", &bits(&[("age", 0)])).unwrap();
    assert_eq!(store.recorded_template_bits().unwrap().get("birthday"), Some(&2));
    assert!(store.record_template_bits("a", &bits(&[("education", 2)])).is_err());
}

#[test]
fn recording_refuses_a_missing_row_an_out_of_range_bit_and_a_contradicting_record() {
    let store = registry();
    assert!(store.record_template_bits("absent", &bits(&[("age", 0)])).is_err());
    store.upsert(&row("a")).unwrap();
    store.upsert(&row("b")).unwrap();
    assert!(store.record_template_bits("a", &bits(&[("age", 63)])).is_err());
    store.record_template_bits("a", &bits(&[("age", 0)])).unwrap();
    store.record_template_bits("b", &bits(&[("age", 1)])).unwrap();
    assert!(matches!(store.recorded_template_bits(), Err(LocusKitError::InvalidContent(_))));
}

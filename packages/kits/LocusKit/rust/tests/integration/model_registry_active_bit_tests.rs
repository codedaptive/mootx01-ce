// Twins of Swift's ModelRegistryActiveBitTests.swift: the registry stores
// read and write the whole `is_active` bitmap, and bit 0 alone decides activity.

use std::collections::BTreeMap;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::encoder_model_store::{EncoderModelRow, EncoderModelStore, Pooling};
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};
use persistence_kit::types::TypedValue;

use crate::model_registry_rows::{encoder_row, recipe_row, set_stored_bitmap, stored_bitmap, NOW};

#[test]
fn encoder_constructor_flags_round_trip_through_registry() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let registry = EncoderModelStore::new(store.storage().unwrap());
    for (id, active) in [("a-inactive", false), ("b-active", true)] {
        registry.upsert(&EncoderModelRow::new(
            id.into(), "r1".into(), 384, "query".into(), "doc".into(), Pooling::Mean,
            "hash".into(), 60, 2, 32, 512, active,
        )).unwrap();
    }
    let rows = registry.all().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].model_id, "a-inactive");
    assert!(!rows[0].is_active());
    assert_eq!(rows[1].model_id, "b-active");
    assert!(rows[1].is_active());
}

#[test]
fn extractor_constructor_flags_round_trip_through_registry() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let registry = FactExtractorModelStore::new(store.storage().unwrap());
    for (id, active) in [("a-inactive", false), ("b-active", true)] {
        registry.upsert(&FactExtractorModelRow::new(
            id.into(), "provider".into(), "model".into(), "r1".into(), "schema".into(),
            "closure".into(), 16384, 16, active,
        )).unwrap();
    }
    let rows = registry.all().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].recipe_id, "a-inactive");
    assert!(!rows[0].is_active());
    assert_eq!(rows[1].recipe_id, "b-active");
    assert!(rows[1].is_active());
}

#[test]
fn encoder_upsert_preserves_bitmap() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let registry = EncoderModelStore::new(store.storage().unwrap());
    registry.upsert(&encoder_row("a", 2)).unwrap();
    registry.upsert(&encoder_row("b", 3)).unwrap();
    let rows = registry.all().unwrap();
    assert_eq!(rows.iter().map(|row| row.state_bitmap).collect::<Vec<_>>(), vec![2, 3]);
    assert_eq!(rows.iter().map(|row| row.is_active()).collect::<Vec<_>>(), vec![false, true]);
    let active = registry.active().unwrap().unwrap();
    assert_eq!(active.state_bitmap, 3);
    assert_eq!(active.model_id, "b");
}

#[test]
fn encoder_raw_legacy_values_decode() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let storage = store.storage().unwrap();
    for (id, flag) in [("a-inactive", 0), ("b-active", 1)] {
        let values = BTreeMap::from([
            ("model_id".into(), TypedValue::Text(id.into())),
            ("model_version".into(), TypedValue::Text("r1".into())),
            ("dim".into(), TypedValue::Int(384)),
            ("query_prefix".into(), TypedValue::Text("query".into())),
            ("doc_prefix".into(), TypedValue::Text("doc".into())),
            ("pooling".into(), TypedValue::Text("mean".into())),
            ("tokenizer_hash".into(), TypedValue::Text("hash".into())),
            ("window_words".into(), TypedValue::Int(60)),
            ("overlap_divisor".into(), TypedValue::Int(2)),
            ("max_spans".into(), TypedValue::Int(32)),
            ("max_sequence".into(), TypedValue::Int(512)),
            ("is_active".into(), TypedValue::Int(flag)),
            ("ext".into(), TypedValue::Null),
        ]);
        storage.row_store().upsert("encoder_models", values, &["model_id".into()]).unwrap();
    }
    let registry = EncoderModelStore::new(storage.clone());
    let rows = registry.all().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].model_id, "a-inactive");
    assert!(!rows[0].is_active());
    assert_eq!(rows[1].model_id, "b-active");
    assert!(rows[1].is_active());
    let active = registry.active().unwrap().unwrap();
    assert_eq!(active.model_id, "b-active");
    assert!(active.is_active());
    let raw = storage.row_store().query("encoder_models", None, &[], None, None).unwrap();
    assert_eq!(raw.len(), 2);
    for row in raw {
        match row.get("model_id") {
            Some(TypedValue::Text(id)) if id == "a-inactive" => assert_eq!(row.get("is_active"), Some(&TypedValue::Int(0))),
            Some(TypedValue::Text(id)) if id == "b-active" => assert_eq!(row.get("is_active"), Some(&TypedValue::Int(1))),
            _ => panic!("unexpected encoder row"),
        }
    }
}

#[test]
fn encoder_raw_extended_values_decode() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let storage = store.storage().unwrap();
    let registry = EncoderModelStore::new(storage.clone());
    for id in ["a", "b"] {
        registry.upsert(&EncoderModelRow::new(
            id.into(), "r1".into(), 384, "query".into(), "doc".into(), Pooling::Mean,
            "hash".into(), 60, 2, 32, 512, false,
        )).unwrap();
    }
    set_stored_bitmap(storage.as_ref(), "encoder_models", "model_id", "a", 2);
    assert!(registry.active().unwrap().is_none());
    assert_eq!(stored_bitmap(storage.as_ref(), "encoder_models", "model_id", "a"), TypedValue::Int(2));
    assert!(!registry.all().unwrap()[0].is_active());
    set_stored_bitmap(storage.as_ref(), "encoder_models", "model_id", "b", 3);
    let rows = registry.all().unwrap();
    assert!(!rows[0].is_active());
    assert!(rows[1].is_active());
    assert_eq!(registry.active().unwrap().unwrap().model_id, "b");
    assert_eq!(stored_bitmap(storage.as_ref(), "encoder_models", "model_id", "a"), TypedValue::Int(2));
    assert_eq!(stored_bitmap(storage.as_ref(), "encoder_models", "model_id", "b"), TypedValue::Int(3));
}

#[test]
fn recipe_upsert_preserves_bitmap() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let registry = FactExtractorModelStore::new(store.storage().unwrap());
    registry.upsert(&recipe_row("a", 2)).unwrap();
    registry.upsert(&recipe_row("b", 3)).unwrap();
    let rows = registry.all().unwrap();
    assert_eq!(rows.iter().map(|row| row.state_bitmap).collect::<Vec<_>>(), vec![2, 3]);
    assert_eq!(rows.iter().map(|row| row.is_active()).collect::<Vec<_>>(), vec![false, true]);
    let active = registry.active().unwrap().unwrap();
    assert_eq!(active.state_bitmap, 3);
    assert_eq!(active.recipe_id, "b");
}

#[test]
fn recipe_raw_legacy_values_decode() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let storage = store.storage().unwrap();
    for (id, flag) in [("a-inactive", 0), ("b-active", 1)] {
        let values = BTreeMap::from([
            ("recipe_id".into(), TypedValue::Text(id.into())),
            ("provider_id".into(), TypedValue::Text("provider".into())),
            ("model_id".into(), TypedValue::Text("model".into())),
            ("model_version".into(), TypedValue::Text("r1".into())),
            ("schema_version".into(), TypedValue::Text("schema".into())),
            ("extractor_kind".into(), TypedValue::Text("closure".into())),
            ("maximum_input_characters".into(), TypedValue::Int(16384)),
            ("maximum_facts_per_source".into(), TypedValue::Int(16)),
            ("is_active".into(), TypedValue::Int(flag)),
        ]);
        storage.row_store().upsert("fact_extractor_models", values, &["recipe_id".into()]).unwrap();
    }
    let registry = FactExtractorModelStore::new(storage.clone());
    let rows = registry.all().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].recipe_id, "a-inactive");
    assert!(!rows[0].is_active());
    assert_eq!(rows[1].recipe_id, "b-active");
    assert!(rows[1].is_active());
    let active = registry.active().unwrap().unwrap();
    assert_eq!(active.recipe_id, "b-active");
    assert!(active.is_active());
    let raw = storage.row_store().query("fact_extractor_models", None, &[], None, None).unwrap();
    assert_eq!(raw.len(), 2);
    for row in raw {
        match row.get("recipe_id") {
            Some(TypedValue::Text(id)) if id == "a-inactive" => assert_eq!(row.get("is_active"), Some(&TypedValue::Int(0))),
            Some(TypedValue::Text(id)) if id == "b-active" => assert_eq!(row.get("is_active"), Some(&TypedValue::Int(1))),
            _ => panic!("unexpected extractor row"),
        }
    }
}

#[test]
fn recipe_raw_extended_values_decode() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let storage = store.storage().unwrap();
    let registry = FactExtractorModelStore::new(storage.clone());
    for id in ["a", "b"] {
        registry.upsert(&FactExtractorModelRow::new(
            id.into(), "provider".into(), "model".into(), "r1".into(), "schema".into(),
            "closure".into(), 16384, 16, false,
        )).unwrap();
    }
    set_stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "a", 2);
    assert!(registry.active().unwrap().is_none());
    assert_eq!(stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "a"), TypedValue::Int(2));
    assert!(!registry.all().unwrap()[0].is_active());
    set_stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "b", 3);
    let rows = registry.all().unwrap();
    assert!(!rows[0].is_active());
    assert!(rows[1].is_active());
    assert_eq!(registry.active().unwrap().unwrap().recipe_id, "b");
    assert_eq!(stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "a"), TypedValue::Int(2));
    assert_eq!(stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "b"), TypedValue::Int(3));
}

#[test]
fn active_recipe_upsert_demotes_only_active_bit() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let storage = store.storage().unwrap();
    let registry = FactExtractorModelStore::new(storage.clone());
    for (id, active) in [("a", false), ("b", true)] {
        if id == "b" {
            set_stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "a", 3);
        }
        registry.upsert(&FactExtractorModelRow::new(
            id.into(), "provider".into(), "model".into(), "r1".into(), "schema".into(),
            "closure".into(), 16384, 16, active,
        )).unwrap();
    }
    assert_eq!(stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "a"), TypedValue::Int(2));
    assert_eq!(stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "b"), TypedValue::Int(1));
    let rows = registry.all().unwrap();
    assert!(!rows[0].is_active());
    assert!(rows[1].is_active());
    assert_eq!(rows[1].recipe_id, "b");
}

#[test]
fn unchanged_active_recipe_does_not_invalidate_debt() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let registry = FactExtractorModelStore::new(store.storage().unwrap());
    registry.upsert(&recipe_row("a", 3)).unwrap();
    let id = "cccccccc-cccc-4ccc-8ccc-cccccccccccc";
    let mut drawer = Drawer::new(id, "content", "dddddddd-dddd-4ddd-8ddd-dddddddddddd", "test", NOW, "test");
    drawer.udc_code = "001".into();
    store.add_drawer(&drawer, NOW).unwrap();
    store.set_facts_extracted_at(id, NOW).unwrap();
    assert_eq!(store.count_fact_extraction_debt().unwrap(), 0);
    registry.upsert(&recipe_row("a", 1)).unwrap();
    assert_eq!(store.count_fact_extraction_debt().unwrap(), 0);
    assert!(store.get_drawer(id).unwrap().unwrap().are_facts_extracted());
    assert_eq!(registry.active().unwrap().unwrap().state_bitmap, 1);
}

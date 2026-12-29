// Twins of Swift's RegistryActiveBitTests.swift: activation moves bit 0 of
// `is_active` and keeps every other bit, and every reader of the active recipe
// tests bit 0 alone.

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::encoder_model_store::{EncoderModelRow, EncoderModelStore, Pooling};
use locus_kit::error::LocusKitError;
use locus_kit::fact_derivation_binding::{
    FactDerivationPublicationContext, FactDerivationPublicationDecision, FactDerivationSourceGuard,
};
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};
use persistence_kit::types::TypedValue;
use persistence_kit::RowStore;

use crate::model_registry_rows::{recipe_row, set_stored_bitmap, stored_bitmap, NOW};

#[test]
fn encoder_activation_preserves_other_bits() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let storage = store.storage().unwrap();
    let registry = EncoderModelStore::new(storage.clone());
    for id in ["a", "b"] {
        registry.upsert(&EncoderModelRow::new(
            id.into(), "r1".into(), 384, "query".into(), "doc".into(), Pooling::Mean,
            "hash".into(), 60, 2, 32, 512, false,
        )).unwrap();
    }
    set_stored_bitmap(storage.as_ref(), "encoder_models", "model_id", "a", 3);
    set_stored_bitmap(storage.as_ref(), "encoder_models", "model_id", "b", 2);
    registry.activate("b").unwrap();
    assert_eq!(stored_bitmap(storage.as_ref(), "encoder_models", "model_id", "a"), TypedValue::Int(2));
    assert_eq!(stored_bitmap(storage.as_ref(), "encoder_models", "model_id", "b"), TypedValue::Int(3));
}

#[test]
fn recipe_activation_preserves_other_bits() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let storage = store.storage().unwrap();
    let registry = FactExtractorModelStore::new(storage.clone());
    for id in ["a", "b"] {
        registry.upsert(&FactExtractorModelRow::new(
            id.into(), "provider".into(), "model".into(), "r1".into(), "schema".into(),
            "closure".into(), 16384, 16, false,
        )).unwrap();
    }
    set_stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "a", 3);
    set_stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "b", 2);
    registry.activate("b").unwrap();
    assert_eq!(stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "a"), TypedValue::Int(2));
    assert_eq!(stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "b"), TypedValue::Int(3));
}

type Reader = fn(&InMemoryDrawerStore, &str) -> Option<usize>;

#[test]
fn fact_extraction_readers_accept_recipe_with_other_bits() {
    let readers: [(&str, Reader, Option<usize>); 4] = [
        ("publish_extracted_facts",
         |store, id| store.publish_extracted_facts(id, "test content", "a", &[], NOW).unwrap(), Some(0)),
        ("publish_extracted_facts_with_derivation", |store, id| {
            let context = FactDerivationPublicationContext::new("result-1", "work-1", "revision-1", 0);
            let mut accept = |_: &dyn RowStore, _: &FactDerivationSourceGuard|
                -> Result<FactDerivationPublicationDecision, LocusKitError> {
                Ok(FactDerivationPublicationDecision::RetainExisting)
            };
            store.publish_extracted_facts_with_derivation(id, "test content", "a", &[], NOW, &context, &mut accept)
                .unwrap()
        }, Some(0)),
        ("mark_fact_extraction_rejected",
         |store, id| store.mark_fact_extraction_rejected(id, "test content", "a", NOW).unwrap(), Some(1)),
        ("mark_fact_extraction_settled",
         |store, id| store.mark_fact_extraction_settled(id, "test content", "a", NOW).unwrap(), Some(1)),
    ];
    let id = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
    for (name, read, active_result) in readers {
        for (stored, expected, extracted) in [(3, active_result, true), (2, None, false)] {
            let store = InMemoryDrawerStore::new(NOW, None).unwrap();
            let storage = store.storage().unwrap();
            FactExtractorModelStore::new(storage.clone()).upsert(&recipe_row("a", 0)).unwrap();
            set_stored_bitmap(storage.as_ref(), "fact_extractor_models", "recipe_id", "a", stored);
            let mut drawer = Drawer::new(id, "test content", "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb", "test", NOW, "test");
            drawer.udc_code = "001".into();
            store.add_drawer(&drawer, NOW).unwrap();
            assert_eq!(read(&store, id), expected, "{name} with is_active {stored}");
            assert_eq!(store.get_drawer(id).unwrap().unwrap().are_facts_extracted(), extracted,
                       "{name} with is_active {stored}: facts extracted");
        }
    }
}

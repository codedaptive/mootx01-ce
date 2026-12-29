//! The published source and fact the gate-refusal tests refuse to change:
//! `gate_refusal_carried_out_tests`.

use std::collections::BTreeMap;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};
use locus_kit::kg_fact::KGFact;
use persistence_kit::{Column, StoragePredicate, TypedValue};

pub(crate) const NOW: i64 = 1_790_000_000;
pub(crate) const SOURCE: &str = "11111111-1111-4111-8111-111111111111";
pub(crate) const CONTENT: &str = "Jack's birthday is June 20th.";
pub(crate) const SCHEMA: &str = "kgfact-extraction-v1";

pub(crate) fn recipe(id: &str, version: &str) -> FactExtractorModelRow {
    FactExtractorModelRow {
        recipe_id: id.into(), provider_id: "test-provider".into(), model_id: "test-model".into(),
        model_version: version.into(), schema_version: SCHEMA.into(), extractor_kind: "closure".into(),
        maximum_input_characters: 16_384, maximum_facts_per_source: 16, state_bitmap: 0,
    }
}

pub(crate) fn claim(id: &str, version: &str) -> KGFact {
    let mut fact = KGFact::new(id.into(), "Jack".into(), "birthday".into(), "June 20th".into(), SOURCE.into(), NOW);
    fact.evidence_quote = "Jack's birthday is June 20th".into();
    fact.extractor_model_version = version.into();
    fact.extraction_schema_version = SCHEMA.into();
    fact
}

pub(crate) fn plant_forbidden(store: &InMemoryDrawerStore, table: &str, id: &str, bitmap: i64) {
    store.storage().unwrap().row_store().update(table,
        BTreeMap::from([("adjectiveBitmap".into(), TypedValue::Bitmap(
            (bitmap & !((63 << 6) | (63 << 12))) | (48 << 6) | (32 << 12)))]),
        &StoragePredicate::Eq(Column::new(table, "id"), TypedValue::Text(id.into()))).unwrap();
}

pub(crate) fn published_store() -> InMemoryDrawerStore {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    let recipes = FactExtractorModelStore::new(store.storage().unwrap());
    recipes.upsert(&recipe("recipe-r1", "r1")).unwrap();
    recipes.activate("recipe-r1").unwrap();
    let mut source = Drawer::new(SOURCE, CONTENT, "00000000-0000-4000-8000-000000000001", "bilby", NOW, "test-v1");
    source.udc_code = "001".into();
    store.add_drawer(&source, NOW).unwrap();
    store.publish_extracted_facts(SOURCE, CONTENT, "recipe-r1", &[claim("fact-old", "r1")], NOW).unwrap();
    let fact = store.get_kg_fact("fact-old").unwrap().unwrap();
    plant_forbidden(&store, "kg_facts", "fact-old", fact.adjective_bitmap);
    recipes.upsert(&recipe("recipe-r2", "r2")).unwrap();
    recipes.activate("recipe-r2").unwrap();
    store
}

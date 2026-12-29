// codechi:test zit
//! Pin 8: withdrawal and the publication's retire set the bit on the retired row.

use locus_kit::drawer::Drawer;
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};
use locus_kit::kg_fact::KGFact;

use super::support::{NOW, each_store, fact};

#[test]
fn withdrawal_sets_the_bit() {
    each_store("withdraw-sets", |store| {
        let axes: i64 = 2 | (1 << 13);
        store.add_kg_fact(&fact("w1", axes)).unwrap();
        assert!(!store.get_kg_fact("w1").unwrap().expect("w1").is_fact_vectors_indexed());

        store.withdraw_kg_fact("w1", "test", None, NOW).unwrap();

        let retired = store.get_kg_fact("w1").unwrap().expect("w1");
        assert_eq!(retired.operational_bitmap, axes | KGFact::FACT_VECTORS_INDEXED_FLAG);
        assert_eq!(store.retired_fact_vector_holders(10, None).unwrap(), vec!["w1".to_string()]);
        assert_eq!(store.count_fact_vector_debt().unwrap(), 0);
    });
}

#[test]
fn publication_retire_sets_the_bit() {
    each_store("publication", |store| {
        let recipes = FactExtractorModelStore::new(store.storage().expect("storage"));
        recipes
            .upsert(&FactExtractorModelRow {
                recipe_id: "recipe-a".into(),
                provider_id: "test-provider".into(),
                model_id: "test-model".into(),
                model_version: "r1".into(),
                schema_version: "kgfact-extraction-v1".into(),
                extractor_kind: "closure".into(),
                maximum_input_characters: 16_384,
                maximum_facts_per_source: 16,
                state_bitmap: 0,
            })
            .unwrap();
        recipes.activate("recipe-a").unwrap();
        let source_id = "11111111-1111-4111-8111-111111111111";
        let content = "Jack's birthday is June 20th.";
        let mut source = Drawer::new(
            source_id, content, "00000000-0000-4000-8000-000000000001", "bilby", NOW, "test-v1",
        );
        source.udc_code = "001".into();
        store.add_drawer(&source, NOW).unwrap();
        let extracted = |id: &str| {
            let mut f = KGFact::new(
                id.to_string(),
                "Jack".to_string(),
                "birthday".to_string(),
                "June 20th".to_string(),
                source_id.to_string(),
                NOW,
            );
            f.evidence_quote = "Jack's birthday is June 20th".into();
            f.extraction_schema_version = "kgfact-extraction-v1".into();
            f
        };
        // The replaced fact's bit is clear, as it is after an encoder
        // activation cleared it and before the duty re-encoded it.
        store.add_kg_fact(&extracted("fact-old")).unwrap();

        let filed = store
            .publish_extracted_facts(source_id, content, "recipe-a", &[extracted("fact-new")], NOW)
            .unwrap();

        assert_eq!(filed, Some(1));
        assert!(
            store.get_kg_fact("fact-old").unwrap().expect("old").is_fact_vectors_indexed(),
            "the retired fact is handed to the sweep"
        );
        assert_eq!(store.retired_fact_vector_holders(10, None).unwrap(), vec!["fact-old".to_string()]);
        let owed: Vec<String> =
            store.fact_vector_debt_batch(10, None).unwrap().into_iter().map(|f| f.id).collect();
        assert_eq!(owed, vec!["fact-new".to_string()]);
    });
}

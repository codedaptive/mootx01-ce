// codechi:test rit
//! Pin 8: the publication leaves a fact whose state raw is undeclared untouched.

use locus_kit::drawer::Drawer;
use persistence_kit::Storage;
use locus_kit::fact_extractor_model_store::{FactExtractorModelRow, FactExtractorModelStore};
use locus_kit::kg_fact::KGFact;

use super::support::{NOW, each_store};

/// Overwrites one kg_facts row's state raw (bits 0-5 of `adjectiveBitmap`). The
/// fixture writes past the store's write seam, as the other bitmap fixtures do,
/// so a raw the store would not accept can still be seeded.
fn write_state_raw(storage: &dyn Storage, id: &str, raw: i64) {
    storage
        .row_store()
        .update(
            "kg_facts",
            std::collections::BTreeMap::from([(
                "adjectiveBitmap".to_string(),
                persistence_kit::TypedValue::Bitmap(raw),
            )]),
            &persistence_kit::StoragePredicate::Eq(
                persistence_kit::Column::new("kg_facts", "id"),
                persistence_kit::TypedValue::Text(id.to_string()),
            ),
        )
        .expect("update kg_fact state raw");
}

/// A publication retires only the Cluster-A fact it replaces. A stored fact at
/// undeclared raw 4 is not Cluster A, so the publication leaves its row alone,
/// exactly as it leaves raw 32: neither is retired and neither has bit 14 set.
/// Raw 4 reads as the rejected raw 32 everywhere else, and the replacement guard
/// reads it the same way.
#[test]
fn publication_leaves_undeclared_raw_4_untouched_like_raw_32() {
    each_store("publication-undeclared", |store| {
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
        store.add_kg_fact(&extracted("fact-undeclared")).unwrap();
        store.add_kg_fact(&extracted("fact-terminal")).unwrap();
        let storage = store.storage().expect("storage");
        write_state_raw(storage.as_ref(), "fact-undeclared", 4);
        write_state_raw(storage.as_ref(), "fact-terminal", 32);

        let filed = store
            .publish_extracted_facts(source_id, content, "recipe-a", &[extracted("fact-new")], NOW)
            .unwrap();

        assert_eq!(filed, Some(1));
        for id in ["fact-undeclared", "fact-terminal"] {
            let row = store.get_kg_fact(id).unwrap().expect(id);
            assert!(!row.is_fact_vectors_indexed(), "{id} is not retired by the publication");
        }
        assert!(
            store.retired_fact_vector_holders(10, None).unwrap().is_empty(),
            "neither undeclared raw 4 nor terminal raw 32 is a holder"
        );
    });
}

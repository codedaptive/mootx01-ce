use std::sync::Arc;

use genius_locus_kit::derivations::{DerivationOutcome, DerivationStore, FactDerivationAdapter};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::kg_fact::KGFactOrigin;

use super::support::{capture, open, spec, FakeExtractor, NOW, SOURCE};

#[test]
fn recipe_refresh_follows_accepted_result_and_preserves_manual_fact() {
    let (mut coordinator, handle, store) = open();
    let drawer_id = capture(&coordinator, &handle, SOURCE);
    coordinator
        .activate_fact_extractor(
            Arc::new(FakeExtractor {
                spec: spec(),
                empty: false,
                grounded: true,
            }),
            "nuextract-b1-q8-v1",
            &handle,
        )
        .unwrap();
    coordinator
        .run_fact_extraction_batch(&handle, 16, NOW)
        .unwrap();
    let old_machine_id = store.all_kg_facts().unwrap()[0].id.clone();
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    let derivations = DerivationStore::new(storage);
    let source = store.get_drawer(&drawer_id).unwrap().unwrap();
    let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    let work = FactDerivationAdapter::work_key(&estate_id, &source);
    let old_accepted = derivations.accepted(&work).unwrap().unwrap();
    let manual = coordinator
        .add_kg_fact_with_id_and_origin(
            &handle,
            "manual-jack-birthday-note",
            "Jack",
            "birthday-note",
            "confirmed by Bob",
            &drawer_id,
            &KGFactOrigin {
                added_by: "human".into(),
                ..KGFactOrigin::default()
            },
            NOW,
        )
        .unwrap();

    let mut replacement_spec = spec();
    replacement_spec.model_id = "nuextract-replacement".into();
    replacement_spec.schema_version = "kgfact-extraction-v2".into();
    assert_eq!(
        coordinator
            .activate_fact_extractor(
                Arc::new(FakeExtractor {
                    spec: replacement_spec,
                    empty: false,
                    grounded: true,
                }),
                "nuextract-replacement-v2",
                &handle,
            )
            .unwrap(),
        1
    );
    let report = coordinator
        .run_fact_extraction_batch(&handle, 16, NOW)
        .unwrap();
    let selected = derivations.accepted(&work).unwrap().unwrap();
    // The active recipe's result is selected, and its identical claim
    // refreshes the stored row in place: nothing new is filed, the id is kept
    // and the row carries the replacement's metadata. Swift twin:
    // `recipeReplacementPreservesManualFacts`.
    assert_ne!(selected.result_id, old_accepted.result_id);
    assert_eq!(report.completed_sources, 1);
    assert_eq!(report.facts_filed, 0);
    let active = store.all_kg_facts().unwrap();
    assert_eq!(active.len(), 2);
    assert!(active.iter().any(|fact| fact.id == manual.id));
    assert!(active.iter().any(|fact| fact.id == old_machine_id && fact.extractor_model_id == "nuextract-replacement"));

    coordinator.activate_fact_extractor(Arc::new(FakeExtractor {
        spec: spec(), empty: true, grounded: true,
    }), "empty-generation", &handle).unwrap();
    assert_eq!(coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap().completed_sources, 1);
    let after_empty = derivations.accepted(&work).unwrap().unwrap();
    let after = store.all_kg_facts().unwrap();
    assert!(after.iter().any(|fact| fact.id == manual.id));
    assert_eq!(after.len(), if after_empty.outcome == DerivationOutcome::CompleteEmpty { 1 } else { 2 });
}

use std::sync::Arc;

use fact_extraction_kit::contract::{
    FactExtractionError, FactExtractionRequest, FactExtractionResponse, FactExtractor,
    FactExtractorModelSpec,
};
use locus_kit::drawer_store::DrawerStore;

use super::support::{capture, open, spec, FakeExtractor, NOW, SOURCE};

#[test]
fn superseded_nonempty_source_owes_debt_and_batch_settles_it() {
    use locus_kit::frames::MutationKind;
    let (mut coordinator, handle, store) = open();
    let id = capture(&coordinator, &handle, SOURCE);
    coordinator.mutate_at(&handle, &id, MutationKind::Supersede, None, NOW).unwrap();
    coordinator.activate_fact_extractor(Arc::new(FakeExtractor { spec: spec(), empty: false, grounded: true }), "history", &handle).unwrap();
    assert_eq!(coordinator.fact_extraction_work_status(&handle, NOW).unwrap().runnable, 1);
    let batch = coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap();
    assert_eq!((batch.completed_sources, batch.facts_filed), (1, 1));
    assert_eq!(coordinator.fact_extraction_work_status(&handle, NOW).unwrap().runnable, 0);
    let facts = store.all_kg_facts().unwrap();
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].source_drawer_id, id);
}

#[test]
fn superseded_empty_and_rejected_sources_retain_distinct_settled_outcomes() {
    use locus_kit::frames::MutationKind;
    let (mut coordinator, handle, store) = open();
    let empty = capture(&coordinator, &handle, "A friendly hello.");
    let rejected = capture(&coordinator, &handle, SOURCE);
    for id in [&empty, &rejected] { coordinator.mutate_at(&handle, id, MutationKind::Supersede, None, NOW).unwrap(); }
    struct Mixed;
    impl FactExtractor for Mixed {
        fn spec(&self) -> &FactExtractorModelSpec {
            static SPEC: std::sync::OnceLock<FactExtractorModelSpec> = std::sync::OnceLock::new();
            SPEC.get_or_init(spec)
        }
        fn extract(&self, request: &FactExtractionRequest) -> Result<FactExtractionResponse, FactExtractionError> {
            FakeExtractor { spec: spec(), empty: request.source_text != SOURCE, grounded: false }.extract(request)
        }
    }
    coordinator.activate_fact_extractor(Arc::new(Mixed), "history", &handle).unwrap();
    let first = coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap();
    assert_eq!((first.completed_sources, first.failed_sources), (1, 1));
    let status = coordinator.fact_extraction_work_status(&handle, NOW).unwrap();
    assert_eq!((status.completed_empty, status.retrying), (1, 1));
    assert_eq!(coordinator.run_fact_extraction_batch(&handle, 16, NOW + 31_000).unwrap().rejected_sources, 1);
    let status = coordinator.fact_extraction_work_status(&handle, NOW + 31_000).unwrap();
    assert_eq!((status.completed_empty, status.rejected, status.runnable), (1, 1, 0));
    assert!(store.all_kg_facts().unwrap().is_empty());
}

#[test]
fn superseded_batch_and_census_exclude_withdrawn_and_expunged_sources() {
    use locus_kit::{adjectives::AdjectiveSensitivity, frames::MutationKind};
    let (mut coordinator, handle, store) = open();
    let historical = capture(&coordinator, &handle, SOURCE);
    let withdrawn = capture(&coordinator, &handle, SOURCE);
    let expunged = capture(&coordinator, &handle, SOURCE);
    coordinator.mutate_at(&handle, &historical, MutationKind::Supersede, None, NOW).unwrap();
    coordinator.withdraw(&handle, &withdrawn, Some("fixture"), NOW).unwrap();
    coordinator.expunge(&handle, &expunged, "fixture", true, NOW, AdjectiveSensitivity::Elevated, false).unwrap();
    coordinator.activate_fact_extractor(Arc::new(FakeExtractor { spec: spec(), empty: false, grounded: true }), "history", &handle).unwrap();
    let before = coordinator.fact_extraction_work_status(&handle, NOW).unwrap();
    let batch = coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap();
    assert_eq!((batch.scanned_sources, batch.completed_sources, batch.facts_filed), (1, 1, 1));
    let after = coordinator.fact_extraction_work_status(&handle, NOW).unwrap();
    for (status, runnable) in [(before, 1), (after, 0)] {
        assert_eq!(status.runnable, runnable);
        assert_eq!((status.waiting_resource, status.deferred, status.disabled, status.in_flight), (0, 0, 0, 0));
        assert_eq!((status.partial, status.retrying, status.blocked, status.rejected), (0, 0, 0, 0));
        assert_eq!((status.not_applicable, status.completed_empty, status.upgrades_owed), (0, 0, 0));
    }
    let facts = store.all_kg_facts().unwrap();
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].source_drawer_id, historical);
}

#[test]
fn superseded_debt_reopens_on_recipe_change() {
    use locus_kit::frames::MutationKind;
    let (mut coordinator, handle, store) = open();
    let id = capture(&coordinator, &handle, SOURCE);
    coordinator.mutate_at(&handle, &id, MutationKind::Supersede, None, NOW).unwrap();
    let extractor = || Arc::new(FakeExtractor { spec: spec(), empty: false, grounded: true });
    coordinator.activate_fact_extractor(extractor(), "history-1", &handle).unwrap();
    assert_eq!(coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap().completed_sources, 1);
    assert_eq!(coordinator.fact_extraction_work_status(&handle, NOW).unwrap().runnable, 0);
    coordinator.activate_fact_extractor(extractor(), "history-2", &handle).unwrap();
    assert_eq!(coordinator.fact_extraction_work_status(&handle, NOW).unwrap().runnable, 1);
    assert_eq!(coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap().completed_sources, 1);
    assert_eq!(coordinator.fact_extraction_work_status(&handle, NOW).unwrap().runnable, 0);
    assert_eq!(store.all_kg_facts().unwrap().len(), 1);
}

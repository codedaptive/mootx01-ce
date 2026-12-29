// codechi:test rit
use std::sync::Arc;

use fact_extraction_kit::{FactExtractor, FactShapeCatalog};
use genius_locus_kit::derivations::{DerivationOutcome, DerivationStore, FactDerivationAdapter};
use locus_kit::{
    adjectives::AdjectiveSensitivity, drawer_store::DrawerStore,
    fact_enumeration::FactCanonicalValueStore,
    fact_query::{FactQuery, FactSourceScope, FactSourceState},
};
use locus_kit::frames::MutationKind;

use super::support::{capture, open, run_one, P11DutyExtractor, NOW};

#[test]
fn published_canonical_facts_history_and_source_work_coverage_use_the_glk_consumer() {
    let (mut coordinator, handle, store) = open();
    let extractor = Arc::new(P11DutyExtractor::new());
    coordinator.activate_fact_extractor(Arc::clone(&extractor) as Arc<dyn FactExtractor>,
        "p11-canonical-duty-v1", &handle).expect("activate deterministic extractor");

    let work_lineage = uuid::Uuid::parse_str("11000000-0000-4000-8000-000000000021").unwrap();
    let old_id = capture(&coordinator, &handle, "Jacke works at Northstar.", work_lineage, AdjectiveSensitivity::Normal, NOW);
    assert_eq!(run_one(&coordinator, &handle).facts_filed, 1);
    let old_source = store.get_drawer(&old_id).unwrap().unwrap();
    let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string().to_lowercase();
    let accepted = DerivationStore::new(DrawerStore::storage(store.as_ref()).unwrap())
        .accepted(&FactDerivationAdapter::typed_work_key(&estate_id, &old_source)).unwrap().unwrap();
    assert_eq!(accepted.outcome, DerivationOutcome::CompleteWithResults);

    coordinator.mutate_at(&handle, &old_id, MutationKind::Supersede, None, NOW)
        .expect("supersede prior source");
    let current_id = capture(&coordinator, &handle, "Jacke works at Acme.", work_lineage, AdjectiveSensitivity::Elevated, NOW + 2);
    assert_eq!(run_one(&coordinator, &handle).facts_filed, 1);
    let birthday_id = capture(&coordinator, &handle, "Jack's birthday is June 20.", uuid::Uuid::new_v4(), AdjectiveSensitivity::Normal, NOW + 3);
    assert_eq!(run_one(&coordinator, &handle).facts_filed, 1);
    let empty_id = capture(&coordinator, &handle, "Hello there.", uuid::Uuid::new_v4(), AdjectiveSensitivity::Normal, NOW + 4);
    assert_eq!(run_one(&coordinator, &handle).completed_sources, 1);
    let rejected_id = capture(&coordinator, &handle, "Lee's birthday is February 30, 1988.", uuid::Uuid::new_v4(), AdjectiveSensitivity::Normal, NOW + 5);
    assert_eq!(run_one(&coordinator, &handle).rejected_sources, 1);
    let deferred_id = capture(&coordinator, &handle, "Jacke has a work anniversary on May 1.", uuid::Uuid::new_v4(), AdjectiveSensitivity::Normal, NOW + 6);

    let birthday_query = FactQuery { text_query: None, max_fact_sensitivity: None, exportable_facts_only: false, object: None, predicate: None, template_mask: None, review_state: None, event_after: None, event_before: None, catalog_id: FactShapeCatalog::CATALOG_ID.into(), shape_id: Some("birthday".into()),
        predicate_ids: vec!["birthday_on".into()], subject: None, scope: FactSourceScope::Estate,
        source_states: [FactSourceState::Current].into_iter().collect(), assertion_kinds: ["asserted".into()].into_iter().collect(),
        polarities: ["positive".into()].into_iter().collect(), modalities: ["factual".into(), "quoted".into()].into_iter().collect(),
        limit: 10, cursor: None };
    let birthday_page = coordinator.query_facts(&handle, &birthday_query, None).expect("GLK birthday query");
    assert_eq!(birthday_page.facts.len(), 1);
    assert_eq!(birthday_page.facts[0].canonical_value.normalized_value, "--06-20");
    assert_eq!(birthday_page.facts[0].canonical_value.temporal_precision.as_deref(), Some("monthDay"));
    assert_eq!(birthday_page.facts[0].fact.evidence_quote, "Jack's birthday is June 20.");
    assert_eq!(birthday_page.facts[0].source.source_id, birthday_id);

    let work_query = FactQuery { text_query: None, max_fact_sensitivity: None, exportable_facts_only: false, object: None, predicate: None, template_mask: None, review_state: None, event_after: None, event_before: None, catalog_id: FactShapeCatalog::CATALOG_ID.into(), shape_id: Some("work".into()),
        predicate_ids: vec!["works_at".into()], subject: Some("Jacke".into()), scope: FactSourceScope::Estate,
        source_states: [FactSourceState::Current, FactSourceState::Superseded].into_iter().collect(),
        assertion_kinds: ["asserted".into()].into_iter().collect(), polarities: ["positive".into()].into_iter().collect(),
        modalities: ["factual".into()].into_iter().collect(), limit: 10, cursor: None };
    let work_page = coordinator.query_facts(&handle, &work_query, None).expect("GLK work history query");
    assert_eq!(work_page.facts.iter().map(|row| row.fact.object.as_str()).collect::<std::collections::BTreeSet<_>>(),
        std::collections::BTreeSet::from(["Acme", "Northstar"]));
    assert_eq!(work_page.facts.iter().find(|row| row.fact.object == "Northstar").unwrap().source.current_state,
        FactSourceState::Superseded);
    assert_eq!(work_page.facts.iter().find(|row| row.fact.object == "Northstar").unwrap().source.visible_successor_ids,
        vec![current_id.clone()]);
    assert!(work_page.coverage.completed_with_facts >= 2);
    assert!(work_page.coverage.completed_empty >= 1);
    assert!(work_page.coverage.rejected >= 1);
    assert!(work_page.coverage.deferred >= 1);
    assert_eq!(work_page.coverage.filtered_negative, 0);
    assert!(!work_page.coverage.complete);
    assert_ne!(empty_id, deferred_id);
    assert_ne!(rejected_id, deferred_id);

    // The current sibling is above the caller's Normal unlock: skipped and
    // counted, never named (LOCUSKIT_SPEC § B-8c).
    let expunge = store.expunge_gated(&old_id, "p11-test", Some("canonical fact scrub"), NOW + 1,
        true, AdjectiveSensitivity::Normal, false).expect("partial lineage expunge");
    assert_eq!(expunge.skipped_above_unlock, 1);
    assert!(expunge.refused_sibling_ids.is_empty());
    assert!(!expunge.scrubbed_ids.contains(&current_id));
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    let rows = storage.row_store();
    let old_fact_ids = work_page.facts.iter().filter(|row| row.source.source_id == old_id)
        .map(|row| row.fact.id.clone()).collect::<Vec<_>>();
    assert!(FactCanonicalValueStore::values(rows.as_ref(), &old_fact_ids).unwrap().is_empty());
    let old_only = FactQuery { scope: FactSourceScope::SourceIDs(vec![old_id.clone()]), ..work_query.clone() };
    assert!(coordinator.query_facts(&handle, &old_only, None).unwrap().facts.is_empty());
    let current_only = FactQuery { scope: FactSourceScope::SourceIDs(vec![current_id.clone()]), ..work_query };
    let surviving = coordinator.query_facts(&handle, &current_only, None).unwrap();
    assert_eq!(surviving.facts.len(), 1);
    assert_eq!(surviving.facts[0].fact.object, "Acme");
}

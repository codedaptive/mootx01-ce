// Past 150 lines: its four batch-outcome tests, one behaviour, just over the limit.

use std::sync::Arc;

use locus_kit::drawer_store::DrawerStore;

use super::support::{capture, open, spec, FakeExtractor, NOW, SOURCE};

#[test]
fn grounded_fact_files_with_provenance_and_settles_debt() {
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
        .expect("activate");
    let report = coordinator
        .run_fact_extraction_batch(&handle, 16, NOW)
        .expect("batch");
    assert_eq!(report.completed_sources, 1);
    assert_eq!(report.facts_filed, 1);
    assert_eq!(report.failed_sources, 0);

    let facts = store.all_kg_facts().expect("facts");
    let fact = &facts[0];
    assert!(uuid::Uuid::parse_str(&fact.id).is_ok());
    assert_eq!(fact.source_drawer_id, drawer_id);
    assert_eq!(fact.evidence_quote, SOURCE);
    assert_eq!(fact.evidence_start, 0);
    assert_eq!(fact.evidence_end, SOURCE.chars().count() as i64);
    assert_eq!(fact.extractor_model_id, "nuextract-test");
    assert_eq!(fact.search_projection_version, "kgfact-search-v1");
    assert!(fact.search_projection.contains("when is Jack's birthday"));
    // Every extracted fact is stored provisional (contract 2.0.0 C17).
    assert!(fact.is_provisional());
    assert!(store
        .get_drawer(&drawer_id)
        .unwrap()
        .unwrap()
        .are_facts_extracted());

    let replay = coordinator
        .run_fact_extraction_batch(&handle, 16, NOW)
        .expect("replay");
    assert_eq!(replay.completed_sources, 0);
    assert_eq!(replay.facts_filed, 0);
}

#[test]
fn empty_response_is_a_valid_zero_fact_completion() {
    let (mut coordinator, handle, store) = open();
    let drawer_id = capture(&coordinator, &handle, "A friendly hello.");
    coordinator
        .activate_fact_extractor(
            Arc::new(FakeExtractor {
                spec: spec(),
                empty: true,
                grounded: true,
            }),
            "nuextract-b1-q8-v1",
            &handle,
        )
        .expect("activate");
    let report = coordinator
        .run_fact_extraction_batch(&handle, 16, NOW)
        .expect("batch");
    assert_eq!(report.completed_sources, 1);
    assert_eq!(report.facts_filed, 0);
    assert!(store.all_kg_facts().unwrap().is_empty());
    assert!(store
        .get_drawer(&drawer_id)
        .unwrap()
        .unwrap()
        .are_facts_extracted());
}

#[test]
fn wholly_ungrounded_output_retries_then_remains_rejected() {
    let (mut coordinator, handle, store) = open();
    let drawer_id = capture(&coordinator, &handle, SOURCE);
    coordinator
        .activate_fact_extractor(
            Arc::new(FakeExtractor {
                spec: spec(),
                empty: false,
                grounded: false,
            }),
            "nuextract-b1-q8-v1",
            &handle,
        )
        .unwrap();
    let result = coordinator
        .run_fact_extraction_batch(&handle, 16, NOW)
        .unwrap();
    assert_eq!(result.completed_sources, 0);
    assert_eq!(result.failed_sources, 1);
    assert_eq!(result.facts_filed, 0);
    assert_eq!(result.candidates_rejected, 1);
    assert!(!store
        .get_drawer(&drawer_id)
        .unwrap()
        .unwrap()
        .are_facts_extracted());
    assert_eq!(coordinator.fact_extraction_work_status(&handle, NOW).unwrap().retrying, 1);
    assert_eq!(coordinator.run_fact_extraction_batch(&handle, 16, NOW).unwrap().failed_sources, 0);
    assert_eq!(coordinator.run_fact_extraction_batch(&handle, 16, NOW + 31_000).unwrap().rejected_sources, 1);
    assert_eq!(coordinator.fact_extraction_work_status(&handle, NOW + 31_000).unwrap().rejected, 1);
    assert_eq!(coordinator.pay_duty_until_settled(&handle,
        genius_locus_kit::brain::duty_queue::DutyKind::FactExtraction, NOW + 31_000).unwrap().units_paid, 0);
    assert!(store.all_kg_facts().unwrap().is_empty());
}

#[test]
fn source_exact_chunking_reaches_a_fact_beyond_the_first_model_window() {
    let (mut coordinator, handle, store) = open();
    let prefix = "é😀 Background material. ".repeat(40);
    let source = format!("{prefix}{SOURCE}");
    let drawer_id = capture(&coordinator, &handle, &source);
    let mut bounded_spec = spec();
    bounded_spec.maximum_input_characters = 700;
    coordinator
        .activate_fact_extractor(
            Arc::new(FakeExtractor {
                spec: bounded_spec,
                empty: false,
                grounded: true,
            }),
            "nuextract-original-body-v1",
            &handle,
        )
        .unwrap();

    let report = coordinator
        .run_fact_extraction_batch(&handle, 16, NOW)
        .unwrap();
    assert_eq!(report.completed_sources, 0);
    assert_eq!(report.facts_filed, 0);
    assert_eq!(report.chunks_processed, 1);
    assert!(!store.get_drawer(&drawer_id).unwrap().unwrap().are_facts_extracted());
    assert_eq!(coordinator.pay_duty_until_settled(&handle,
        genius_locus_kit::brain::duty_queue::DutyKind::FactExtraction, NOW).unwrap().units_paid, 1);
    let fact = &store.all_kg_facts().unwrap()[0];
    assert_eq!(fact.source_drawer_id, drawer_id);
    assert_eq!(fact.evidence_quote, SOURCE);
    assert_eq!(fact.evidence_start, prefix.chars().count() as i64);
    assert_eq!(fact.evidence_start_utf8_byte, prefix.len() as i64);
}

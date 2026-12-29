// codechi:test rit
//! Expunge deletes a staged fact-extraction checkpoint of its source.
use super::*;
use super::support::*;

/// F6: a checkpoint that carries STAGED, UNPUBLISHED grounded-fact
/// evidence (`candidates` non-empty, not yet ready to publish because
/// more chunks remain) must not survive an expunge of its source. The
/// debt scan excludes tombstoned drawers, so expunge deletes the
/// checkpoint row itself. Placed in this crate-internal module
/// (not the integration program's `fact_extraction_duty_tests`) because it needs
/// `pub(crate)` access to `fact_checkpoints`/`work_id`/`stream`.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn expunge_deletes_staged_fact_extraction_checkpoint() {
    use fact_extraction_kit::contract::{
        FactCandidate, FactExtractionError, FactExtractionRequest, FactExtractionResponse,
        FactExtractor, FactExtractorKind, FactExtractorModelSpec,
    };

    struct StagingExtractor {
        spec: FactExtractorModelSpec,
        fact_text: &'static str,
    }
    impl FactExtractor for StagingExtractor {
        fn spec(&self) -> &FactExtractorModelSpec { &self.spec }
        fn extract(
            &self, request: &FactExtractionRequest,
        ) -> Result<FactExtractionResponse, FactExtractionError> {
            let candidates = if request.source_text.contains(self.fact_text) {
                vec![FactCandidate { source_attribution_proof: None,
                    subject: "Jack".into(), predicate: "birthday".into(),
                    object: "June 20th".into(), evidence_quote: self.fact_text.into(),
                    confidence: 0.97,
                    assertion_kind: fact_extraction_kit::contract::FactAssertionKind::Asserted,
                    search_aliases: vec![],
                }]
            } else { vec![] };
            Ok(FactExtractionResponse {
                source_digest: request.source_digest.clone(),
                provider_id: self.spec.provider_id.clone(),
                model_id: self.spec.model_id.clone(),
                model_version: self.spec.model_version.clone(),
                schema_version: self.spec.schema_version.clone(),
                candidates,
            })
        }
    }

    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    // The fact duty publishes through the derivation ledger and its
    // binding table, so the estate carries both schemas like any
    // fact-duty estate does.
    let storage = store.storage().expect("storage");
    storage.open(&crate::derivations::DerivationStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    let handle = coord.open(store, OwnerCredentials::new("owner"), 0, 100).expect("open");
    let fact_text = "Jack's birthday is June 20th.";
    let tail = "é😀 trailing filler content. ".repeat(40);
    let source = format!("{fact_text}{tail}");
    let drawer = coord.capture(&handle, cap_frame(&source), NOW).expect("capture");
    let spec = FactExtractorModelSpec {
        provider_id: "test-provider".into(), model_id: "nuextract-test".into(),
        model_version: "q8".into(), schema_version: "kgfact-extraction-v1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 700, maximum_facts_per_source: 8,
    };
    coord.activate_fact_extractor(
        std::sync::Arc::new(StagingExtractor { spec, fact_text }),
        "nuextract-expunge-checkpoint-v1", &handle,
    ).unwrap();
    coord.permit_fact_extraction_for_testing(&handle, NOW).unwrap();

    let report = coord.run_fact_extraction_batch(&handle, 16, NOW).unwrap();
    assert_eq!(report.chunks_processed, 1, "precondition: only the first chunk ran this batch");

    let checkpoints = coord.fact_checkpoints(&handle).expect("fact checkpoints");
    let checkpoint_id = crate::brain::fact_extraction_workflow::work_id(&drawer.id);
    let stream = crate::brain::fact_extraction_workflow::stream();
    let staged_payload = checkpoints.read(&checkpoint_id, &stream).unwrap()
        .expect("precondition: a checkpoint row exists for this source");
    let staged: serde_json::Value = serde_json::from_slice(&staged_payload).unwrap();
    assert!(
        !staged["candidates"].as_array().unwrap().is_empty(),
        "precondition: the checkpoint holds a staged, unpublished candidate"
    );

    coord.expunge(&handle, &drawer.id, "F6 test expunge", true, NOW,
        locus_kit::adjectives::AdjectiveSensitivity::Elevated, false).expect("expunge");

    assert!(
        checkpoints.read(&checkpoint_id, &stream).unwrap().is_none(),
        "expunge must delete the retained checkpoint, not leave the staged evidence forever"
    );
}

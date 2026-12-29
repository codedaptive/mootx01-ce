// codechi:test rit
//! Typed claims and quality: partial shape survivors, claim rebinding, and quality
//! against completeness.

use super::*;
use super::test_support::*;

#[test]
fn partial_shape_survivors_are_grounded_persisted_and_never_complete_coverage() {
    let text="Ada's birthday is June 20.";
    let span=FactSourceSpan {start:0,end:text.len(),start_utf8_byte:0,end_utf8_byte:text.len()};
    let request=FactExtractionRequest {source_id:"source".into(),source_digest:DerivationIdentity::content_digest(text),source_text:text.into(),eligible_source_spans:vec![span.clone()],maximum_facts:8};
    let spec=FactExtractorModelSpec {provider_id:"fixture".into(),model_id:"partial".into(),model_version:"1".into(),schema_version:"canonical-facts-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:1024,maximum_facts_per_source:8};
    let candidate=FactCandidate { source_attribution_proof: None,subject:"Ada".into(),predicate:"birthday_on".into(),object:"June 20".into(),evidence_quote:text.into(),confidence:0.99,assertion_kind:FactAssertionKind::Asserted,search_aliases:vec![]};
    let value=CanonicalFactNormalizer::normalize(CanonicalFactInput {candidate:&candidate,polarity:CanonicalFactPolarity::Positive,modality:CanonicalFactModality::Factual,attribution:None}).unwrap();
    let result=ShapedFactResult {response:FactExtractionResponse {source_digest:request.source_digest.clone(),provider_id:spec.provider_id.clone(),model_id:spec.model_id.clone(),model_version:spec.model_version.clone(),schema_version:spec.schema_version.clone(),candidates:vec![candidate.clone()]},canonical_candidates:vec![ShapedFactCandidate {candidate,canonical_value:value,judge_source:Default::default()}],coverage:FactShapeCoverage {requested_shape_ids:vec!["birthday".into(),"location".into()],covered_spans_by_shape:BTreeMap::from([("birthday".into(),vec![span.clone()])]),unsupported_shape_ids:vec![],unattempted_shape_ids:vec!["location".into()],complete:false},rejected_reasons:vec![],outcome:ShapedFactOutcome::Partial,stop_reason:Some("second shape group failed".into())};
    let chunk=FactSourceChunk {text:text.into(),span};let mut progress=TypedFactProgress::default();
    assert!(progress.append(&result,&[],None,&request,&chunk,&spec,None,&result.coverage.requested_shape_ids).is_ok());
    assert_eq!(progress.candidates.len(),1);assert!(progress.covered_ranges.is_empty());
    assert!(progress.partial_ranges_by_shape.contains_key("birthday"));assert!(!progress.partial_ranges_by_shape.contains_key("location"));
    assert!(!progress.coverage().validates(text.len(),DerivationOutcome::CompleteWithResults));
    let mut restored:TypedFactProgress=serde_json::from_slice(&serde_json::to_vec(&progress).unwrap()).unwrap();assert_eq!(restored.candidates.len(),1);
    let mut invalid=result.clone();invalid.canonical_candidates[0].candidate.evidence_quote="invented quote".into();invalid.response.candidates[0].evidence_quote="invented quote".into();
    assert!(matches!(restored.append(&invalid,&[],None,&request,&chunk,&spec,None,&result.coverage.requested_shape_ids),Err(FactExtractionError::InvalidRequest(_))));assert_eq!(restored.candidates.len(),1);
    let mut complete=result;complete.outcome=ShapedFactOutcome::CompleteWithResults;complete.coverage.complete=true;complete.coverage.unattempted_shape_ids.clear();complete.coverage.covered_spans_by_shape.insert("location".into(),vec![chunk.span.clone()]);
    restored.append(&complete,&[],None,&request,&chunk,&spec,None,&complete.coverage.requested_shape_ids).unwrap();
    assert_eq!(restored.candidates.len(),1);assert!(restored.coverage().validates(text.len(),DerivationOutcome::CompleteWithResults));
}

#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_rebind_refreshes_the_same_claim_and_refuses_another_claim() {
    let root=ScratchDir::new("fact-rebind-sqlite");
    let (coordinator, handle, store, storage) = peer(&root.join("estate.sqlite"));
    let source = coordinator.capture(&handle, CaptureFrame::new(TEXT, CaptureChannel::Typed,
        "rebind-fixture", LatticeAnchor::udc("500"), "test", "test-v1"), NOW).unwrap();
    let spec = FactExtractorModelSpec { provider_id: "controlled".into(), model_id: "rebind".into(),
        model_version: "1".into(), schema_version: "facts-v1".into(),
        extractor_kind: FactExtractorKind::SpecializedModel, maximum_input_characters: 1024,
        maximum_facts_per_source: 8 };
    let recipe = "controlled-rebind";
    FactExtractorModelStore::new(storage.clone()).upsert_preserving_completed(&FactExtractorModelRow::new(
        recipe.into(), spec.provider_id.clone(), spec.model_id.clone(),
        spec.model_version.clone(), spec.schema_version.clone(),
        "specializedModel".into(), 1024,
        8, true), true).unwrap();
    let mut fact = KGFact::new(uuid::Uuid::new_v4().to_string(), "Ada".into(), "birthday_on".into(),
        "June 20".into(), source.id.clone(), NOW);
    fact.evidence_quote = "Ada's birthday is June 20".into();
    fact.evidence_start = 0; fact.evidence_start_utf8_byte = 0;
    fact.evidence_end = fact.evidence_quote.len() as i64;
    fact.evidence_end_utf8_byte = fact.evidence_end;
    fact.source_digest = DerivationIdentity::content_digest(TEXT);
    fact.extractor_provider_id = spec.provider_id.clone(); fact.extractor_model_id = spec.model_id.clone();
    fact.extractor_model_version = spec.model_version.clone(); fact.extraction_schema_version = spec.schema_version.clone();
    let profile = |rank| crate::preferred_worker::QualifiedWorkerProfile {
        task_id: FactDerivationAdapter::TASK_ID.into(), language: "en".into(), shape_ids: BTreeSet::new(),
        package_id: format!("{}@{}", spec.model_id, spec.model_version), provider_recipe_id: recipe.into(),
        contract_version: 1, quality_profile_id: format!("rebind-quality-{rank}"), rank };
    let estate_id = uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    let derivations = DerivationStore::new(storage.clone());
    let work = FactDerivationAdapter::work_key(&estate_id, &source);
    let low = profile(1); let high = profile(2);
    assert_eq!(FactDerivationAdapter::publish_with_profile(&estate_id, &source, recipe, &spec,
        &[fact.clone()], coordinator.estate_for(&handle).unwrap(), &derivations, NOW, Some(&low), None).unwrap(), Some(1));
    let original = derivations.accepted(&work).unwrap().unwrap();
    let original_row = store.get_kg_fact(&fact.id).unwrap().unwrap();
    // The same claim under the same id with new values: a higher-quality
    // result refreshes the row in place (LOCUSKIT_SPEC § FACT_EXTRACTION,
    // Identity refresh). `filed_at` is history, never refreshed; the band is.
    let mut refreshed = fact.clone(); refreshed.filed_at += 1000;
    refreshed.operational_bitmap = (refreshed.operational_bitmap & !(7 << 10)) | (6 << 10);
    assert_eq!(FactDerivationAdapter::publish_with_profile(&estate_id, &source, recipe, &spec,
        &[refreshed], coordinator.estate_for(&handle).unwrap(), &derivations, NOW + 1000, Some(&high), None).unwrap(), Some(0));
    let replacement = derivations.accepted(&work).unwrap().unwrap();
    assert_ne!(replacement.result_id, original.result_id);
    assert_eq!(replacement.quality_profile_id, high.quality_profile_id);
    let row = store.get_kg_fact(&fact.id).unwrap().unwrap();
    assert_eq!(row.filed_at, original_row.filed_at, "history is kept");
    assert_eq!((row.operational_bitmap >> 10) & 7, 6, "the band is refreshed");
    let binding = storage.row_store().query("fact_derivation_bindings", Some(&StoragePredicate::Eq(
        Column::new("fact_derivation_bindings", "id"), TypedValue::Text(fact.id.clone()))), &[], Some(1), None).unwrap();
    assert_eq!(binding[0].get("result_id"), Some(&TypedValue::Text(replacement.result_id.clone())));
    // Another claim under the same id is an identity collision: refused whole.
    let mut other = fact.clone(); other.object = "June 21".into();
    let top = profile(3);
    assert!(FactDerivationAdapter::publish_with_profile(&estate_id, &source, recipe, &spec,
        &[other], coordinator.estate_for(&handle).unwrap(), &derivations, NOW + 2000, Some(&top), None).is_err());
    assert_eq!(derivations.accepted(&work).unwrap().unwrap().result_id, replacement.result_id);
    assert_eq!(store.get_kg_fact(&fact.id).unwrap().unwrap(), row);
}

// Controlled receipt selection tests: model quality is declared by policy;
// these fixtures exercise persistent acceptance, not model intelligence.
fn sqlite_quality_completion_crossover(partial_first:bool) {
    let root=ScratchDir::new("fact-quality-crossover");
    let (_coordinator,handle,_store,storage)=peer(&root.join("estate.sqlite"));
    let revision=SourceRevision::new(uuid::Uuid::from_bytes(handle.estate_uuid).to_string(),
        uuid::Uuid::new_v4().to_string(),DerivationIdentity::content_digest(TEXT),"content-kind:0");
    let work=WorkKey::new(revision.clone(),"fact-extraction","canonical-shaped-grounded-v1",
        FactShapeCatalog::CATALOG_ID,FactDerivationAdapter::typed_target_policy_revision());
    let snapshot=DerivationSourceSnapshot::new(revision,TEXT,true,true);
    let derivations=DerivationStore::new(storage.clone());
    let bytes=br#"{"facts":[{"id":"controlled-ranking-fact"}],"canonicalValues":{}}"#.to_vec();
    let reference=DerivationArtifactRef::new("canonical-facts-v1","kg-canonical-facts.v1",1,
        DerivationIdentity::raw_digest(&bytes),bytes.len() as i64,1);
    let make=|partial:bool| {
        let coverage=DerivationCoverage::new(vec!["birthday".into()],
            BTreeMap::from([("birthday".into(),if partial {vec![]} else {vec![SourceByteRange::new(0,TEXT.len() as i64)]})]),
            vec![],!partial,None);
        DerivationResult::new(work.clone(),"controlled","ranking-fixture","test-recipe",
            if partial {"higher-quality"} else {"lower-quality"},
            if partial {DerivationOutcome::Partial} else {DerivationOutcome::CompleteWithResults},
            coverage,vec![reference.clone()],NOW).unwrap()
    };
    let partial=make(true);let complete=make(false);
    let policy=DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,&work.target_policy_revision,
        BTreeMap::from([("higher-quality".into(),2),("lower-quality".into(),1)]));
    let validate=|_:&DerivationResult,artifacts:&BTreeMap<String,Vec<u8>>,_:&DerivationSourceSnapshot| {
        Ok(artifacts.get("canonical-facts-v1")==Some(&bytes))
    };
    let sequence=if partial_first {[&partial,&complete]} else {[&complete,&partial]};
    for (index,result) in sequence.into_iter().enumerate() {
        derivations.stage(result).unwrap();
        derivations.stage_part(&DerivationResultPart::new(&result.result_id,"canonical-facts-v1",0,bytes.clone())).unwrap();
        let prepared=derivations.prepare(&result.result_id,Some(&snapshot),&policy,Some(&validate)).unwrap().prepared.unwrap();
        assert_eq!(DerivationStore::commit(&prepared,&snapshot,storage.row_store().as_ref()).unwrap(),
            if partial_first && index==1 {DerivationDisposition::Retained} else {DerivationDisposition::Accepted});
    }
    assert_eq!(derivations.accepted(&work).unwrap().unwrap().result_id,partial.result_id);
}

#[test]
fn sqlite_higher_quality_partial_replaces_lower_quality_complete() {
    sqlite_quality_completion_crossover(false);
}

#[test]
fn sqlite_lower_quality_complete_cannot_replace_higher_quality_partial() {
    sqlite_quality_completion_crossover(true);
}

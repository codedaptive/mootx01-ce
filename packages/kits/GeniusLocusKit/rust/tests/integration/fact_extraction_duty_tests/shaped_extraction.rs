use std::sync::Arc;

use fact_extraction_kit::contract::{
    FactAssertionKind, FactExtractionError, FactExtractionRequest,
    FactExtractionResponse, FactExtractor, FactExtractorModelSpec,
};
use genius_locus_kit::{EstateCoordinator, derivations::{DerivationOutcome, DerivationStore, FactDerivationAdapter}};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use super::support::{capture, open, spec, EstateDir, NOW, SOURCE};

struct StreamingTypedExtractor {spec:FactExtractorModelSpec}
impl FactExtractor for StreamingTypedExtractor {
    fn spec(&self)->&FactExtractorModelSpec {&self.spec}
    fn as_shaped(&self)->Option<&dyn fact_extraction_kit::ShapedFactExtractor> {Some(self)}
    fn extract(&self,_:&FactExtractionRequest)->Result<FactExtractionResponse,FactExtractionError> {panic!("typed duty must use shaped provider")}
}
impl fact_extraction_kit::ShapedFactExtractor for StreamingTypedExtractor {
    fn shape_capabilities(&self)->Vec<fact_extraction_kit::FactShapeCapability> {
        vec![fact_extraction_kit::FactShapeCapability {shape_ids:vec!["birthday".into()],languages:vec!["en".into()],text_only:true,
            maximum_input_tokens:512,supported_assertion_kinds:vec![FactAssertionKind::Asserted],template_adapter_id:"streaming-test-v1".into()}]
    }
    fn extract_shaped(&self,r:&fact_extraction_kit::ShapedFactRequest)->Result<fact_extraction_kit::ShapedFactResult,FactExtractionError> {
        use fact_extraction_kit::*;
        let canonical_candidates=if r.request.source_text.contains(SOURCE) {
            let candidate=FactCandidate { source_attribution_proof: None,subject:"Jack".into(),predicate:"birthday_on".into(),object:"June 20th".into(),
                evidence_quote:SOURCE.into(),confidence:0.9,assertion_kind:FactAssertionKind::Asserted,search_aliases:vec![]};
            let canonical_value=CanonicalFactNormalizer::normalize(CanonicalFactInput {candidate:&candidate,polarity:CanonicalFactPolarity::Positive,
                modality:CanonicalFactModality::Factual,attribution:None}).unwrap();
            vec![ShapedFactCandidate {candidate,canonical_value,judge_source:Default::default()}]
        }else{vec![]};
        let rejected=canonical_candidates.is_empty();
        Ok(ShapedFactResult {response:FactExtractionResponse {source_digest:r.request.source_digest.clone(),provider_id:self.spec.provider_id.clone(),
            model_id:self.spec.model_id.clone(),model_version:self.spec.model_version.clone(),schema_version:self.spec.schema_version.clone(),
            candidates:canonical_candidates.iter().map(|item|item.candidate.clone()).collect()},canonical_candidates,
            coverage:FactShapeCoverage {requested_shape_ids:r.shape_ids.clone(),covered_spans_by_shape:r.shape_ids.iter().map(|id|(id.clone(),r.request.eligible_source_spans.clone())).collect(),
                unsupported_shape_ids:vec![],unattempted_shape_ids:vec![],complete:true},
            rejected_reasons:if rejected {vec!["unvalidated_source_clause".into()]}else{vec![]},
            outcome:if rejected {ShapedFactOutcome::Rejected}else{ShapedFactOutcome::CompleteWithResults},stop_reason:None})
    }
}

#[test]
fn typed_rejected_prefix_does_not_hide_later_grounded_fact_or_become_empty_success() {
    for valid_tail in [true,false] {
        let (mut coordinator,handle,store)=open();
        let body=format!("{}{}","Background context. ".repeat(20),if valid_tail {SOURCE}else{"Nothing else."});
        let source=capture(&coordinator,&handle,&body);let mut bounded=spec();bounded.maximum_input_characters=128;
        coordinator.activate_fact_extractor(Arc::new(StreamingTypedExtractor {spec:bounded}),"streaming-test-v1",&handle).unwrap();
        let first=coordinator.prepare_fact_extraction_for_source_ids(&handle,std::slice::from_ref(&source),NOW).unwrap().unwrap().run().unwrap();
        assert_eq!(first.chunks_processed,1);assert_eq!(first.rejected_sources,0);assert_eq!(first.completed_sources,0);
        let mut completed=0;let mut rejected=0;
        for index in 1..16 {
            let report=coordinator.prepare_fact_extraction_for_source_ids(&handle,std::slice::from_ref(&source),NOW+index*1000).unwrap().unwrap().run().unwrap();
            completed+=report.completed_sources;rejected+=report.rejected_sources;
            if completed+rejected>0 {break;}
        }
        assert_eq!(completed,usize::from(valid_tail));assert_eq!(rejected,usize::from(!valid_tail));
        let facts=store.all_kg_facts().unwrap();assert_eq!(facts.len(),usize::from(valid_tail));
        if valid_tail {assert_eq!(facts[0].source_drawer_id,source);assert_eq!(facts[0].evidence_quote,SOURCE);}
    }
}

struct OmittedSiblingExtractor {
    inner: StreamingTypedExtractor,
    seen: std::sync::Mutex<Vec<String>>,
}
impl FactExtractor for OmittedSiblingExtractor {
    fn spec(&self)->&FactExtractorModelSpec {&self.inner.spec}
    fn as_shaped(&self)->Option<&dyn fact_extraction_kit::ShapedFactExtractor> {Some(self)}
    fn extract(&self,_:&FactExtractionRequest)->Result<FactExtractionResponse,FactExtractionError> {panic!("shaped only")}
}
impl fact_extraction_kit::ShapedFactExtractor for OmittedSiblingExtractor {
    fn shape_capabilities(&self)->Vec<fact_extraction_kit::FactShapeCapability> {fact_extraction_kit::ShapedFactExtractor::shape_capabilities(&self.inner)}
    fn extract_shaped(&self,request:&fact_extraction_kit::ShapedFactRequest)->Result<fact_extraction_kit::ShapedFactResult,FactExtractionError> {
        self.seen.lock().unwrap().push(request.request.source_text.clone());
        let mut result=fact_extraction_kit::ShapedFactExtractor::extract_shaped(&self.inner,request)?;
        // A correct birthday fact exists, but another relation field belonging
        // to this same shape was omitted. The shape is not completely covered.
        result.outcome=fact_extraction_kit::ShapedFactOutcome::Partial;
        result.coverage.complete=false;result.coverage.covered_spans_by_shape.clear();
        result.coverage.unattempted_shape_ids=request.shape_ids.clone();
        result.stop_reason=Some("omitted sibling relation array".into());
        Ok(result)
    }
}

#[test]
fn sqlite_partial_shape_fact_is_visible_after_reopen_without_completion_or_shrinking_loop() {
    use locus_kit::{drawer_store_sqlite::SqliteDrawerStore,fact_query::{FactQuery,FactSourceScope,FactSourceState}};
    use std::collections::BTreeSet;
    let dir=EstateDir::new("partial-fact-duty");let path=dir.database();
    let open_sqlite=|| {
        let store=Arc::new(SqliteDrawerStore::from_path(path.to_str().unwrap(),NOW,None,5.0).unwrap());
        let mut coordinator=EstateCoordinator::new();
        let handle=coordinator.open(store.clone() as Arc<dyn DrawerStore>,OwnerCredentials::new("partial-duty"),0,100).unwrap();
        genius_locus_kit::hydration::open_estate_layout(store.storage().unwrap().as_ref()).unwrap();
        coordinator.permit_fact_extraction_for_testing(&handle,NOW).unwrap();
        (coordinator,handle,store)
    };
    let (mut coordinator,handle,store)=open_sqlite();
    let source=capture(&coordinator,&handle,SOURCE);
    let extractor=Arc::new(OmittedSiblingExtractor {inner:StreamingTypedExtractor {spec:spec()},seen:Default::default()});
    coordinator.activate_fact_extractor(extractor.clone(),"omitted-sibling-test",&handle).unwrap();
    let first=coordinator.prepare_fact_extraction_for_source_ids(&handle,std::slice::from_ref(&source),NOW).unwrap().unwrap().run().unwrap();
    assert_eq!(first.facts_filed,1);assert_eq!(first.completed_sources,0);assert_eq!(first.rejected_sources,0);
    assert!(!store.get_drawer(&source).unwrap().unwrap().are_facts_extracted());
    let query=FactQuery {catalog_id:fact_extraction_kit::FactShapeCatalog::CATALOG_ID.into(),shape_id:None,
        predicate_ids:vec!["birthday_on".into()],subject:None,text_query:None,max_fact_sensitivity:None,exportable_facts_only:false,template_mask:None,review_state:None, event_after: None, event_before: None,
        object:None,predicate:None,scope:FactSourceScope::SourceIDs(vec![source.clone()]),
        source_states:BTreeSet::from([FactSourceState::Current]),assertion_kinds:BTreeSet::from(["asserted".into()]),
        polarities:BTreeSet::from(["positive".into()]),modalities:BTreeSet::from(["factual".into()]),limit:10,cursor:None};
    let page=coordinator.query_facts(&handle,&query,None).unwrap();
    assert_eq!(page.facts.len(),1);assert!(!page.coverage.complete);
    let original=page.facts[0].fact.clone();
    for offset in [1000,301000,700000,2000000] {
        coordinator.prepare_fact_extraction_for_source_ids(&handle,std::slice::from_ref(&source),NOW+offset).unwrap().unwrap().run().unwrap();
    }
    assert_eq!(*extractor.seen.lock().unwrap(),vec![SOURCE.to_string(),SOURCE.to_string()]);
    assert_eq!(coordinator.query_facts(&handle,&query,None).unwrap().facts[0].fact,original);
    let storage=store.storage().unwrap();let drawer=store.get_drawer(&source).unwrap().unwrap();
    let work=FactDerivationAdapter::typed_work_key(&uuid::Uuid::from_bytes(handle.estate_uuid).to_string(),&drawer);
    let accepted=DerivationStore::new(storage).accepted(&work).unwrap().unwrap();
    assert_eq!(accepted.outcome,DerivationOutcome::Partial);assert!(!accepted.coverage.complete);
    assert!(accepted.coverage.covered_ranges_by_shape.values().all(Vec::is_empty));
    coordinator.close(&handle).unwrap();drop(coordinator);drop(store);
    let (coordinator,handle,store)=open_sqlite();
    let page=coordinator.query_facts(&handle,&query,None).unwrap();
    assert_eq!(page.facts.len(),1);assert_eq!(page.facts[0].fact,original);assert!(!page.coverage.complete);
    assert!(!store.get_drawer(&source).unwrap().unwrap().are_facts_extracted());
}

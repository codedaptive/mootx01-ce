// codechi:test rit
//! Attribution and template values: short-quote attribution, template secondary fields,
//! and a refused altered template confidence.

use super::*;
use super::test_support::*;

#[test]
// slow: long-source short-quote attribution is published, transferred and reopened across SQLite estates.
fn sqlite_short_quote_attribution_persists_reopens_and_transfers_without_model() {
    let root=ScratchDir::new("fact-attribution");
    let text=format!("assistant: {}\nTry daily stretching.","background ".repeat(150));
    let (a,ah,astore,storage)=peer(&root.join("producer.sqlite"));
    let source=a.capture(&ah,CaptureFrame::new(&text,CaptureChannel::Typed,"proof-fixture",LatticeAnchor::udc("500"),"test","test-v1"),NOW).unwrap();
    a.mutate_at(&ah,&source.id,MutationKind::Confirm,None,NOW).unwrap();let source=astore.get_drawer(&source.id).unwrap().unwrap();
    let spec=FactExtractorModelSpec{provider_id:"controlled".into(),model_id:"proof".into(),model_version:"1".into(),schema_version:"canonical-attribution-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:4096,maximum_facts_per_source:8};
    let recipe="controlled-proof";FactExtractorModelStore::new(storage.clone()).upsert_preserving_completed(&FactExtractorModelRow::new(recipe.into(),spec.provider_id.clone(),spec.model_id.clone(),spec.model_version.clone(),spec.schema_version.clone(),"specializedModel".into(),4096,8,true),true).unwrap();
    let digest=SourceAttributionProof::digest_source(&text);let span=FactSourceSpan{start:0,end:text.chars().count(),start_utf8_byte:0,end_utf8_byte:text.len()};
    let proof=SourceAttributionProof::create_in_chunk(&text,"Try daily stretching.","assistant",&digest,&span).unwrap();
    let raw=FactCandidate{source_attribution_proof:Some(proof.clone()),subject:"assistant".into(),predicate:"instructed".into(),object:"daily stretching".into(),evidence_quote:"Try daily stretching.".into(),confidence:1.,assertion_kind:FactAssertionKind::Asserted,search_aliases:vec![]};
    let value=CanonicalFactNormalizer::normalize(CanonicalFactInput{candidate:&raw,polarity:CanonicalFactPolarity::Positive,modality:CanonicalFactModality::Factual,attribution:Some("assistant".into())}).unwrap();assert_eq!(value.payload_version,2);
    let request=FactExtractionRequest{source_id:source.id.clone(),source_digest:digest.clone(),source_text:text.clone(),eligible_source_spans:vec![span],maximum_facts:8};
    let response=FactExtractionResponse{source_digest:digest.clone(),provider_id:spec.provider_id.clone(),model_id:spec.model_id.clone(),model_version:spec.model_version.clone(),schema_version:spec.schema_version.clone(),candidates:vec![raw]};
    let grounded=FactGroundingValidator::validate(&response,&request,&text,&spec).accepted.pop().unwrap();
    let progress=TypedFactProgress{candidates:vec![TypedFactCandidate{candidate:grounded,canonical_value:value,judge_source:Default::default()}],covered_ranges:vec![SourceByteRange::new(0,text.len() as i64)],..Default::default()};
    let restored:TypedFactProgress=serde_json::from_slice(&serde_json::to_vec(&progress).unwrap()).unwrap();assert_eq!(restored.candidates[0].candidate.source_attribution_proof.as_ref(),Some(&proof));
    let mut fact=KGFact::new(uuid::Uuid::new_v4().to_string(),"assistant".into(),"instructed".into(),"daily stretching".into(),source.id.clone(),NOW);
    fact.evidence_quote="Try daily stretching.".into();fact.evidence_start=proof.evidence_span.start as i64;fact.evidence_end=proof.evidence_span.end as i64;fact.evidence_start_utf8_byte=proof.evidence_span.start_utf8_byte as i64;fact.evidence_end_utf8_byte=proof.evidence_span.end_utf8_byte as i64;
    fact.source_digest=digest;fact.extractor_provider_id=spec.provider_id.clone();fact.extractor_model_id=spec.model_id.clone();fact.extractor_model_version=spec.model_version.clone();fact.extraction_schema_version=spec.schema_version.clone();
    let estate_id=uuid::Uuid::from_bytes(ah.estate_uuid).to_string();let derivations=DerivationStore::new(storage.clone());
    assert_eq!(FactDerivationAdapter::publish_typed_with_profile(&estate_id,&source,recipe,&spec,None,&[fact],&restored,a.estate_for(&ah).unwrap(),&derivations,NOW,None,None).unwrap(),Some(1));
    let work=FactDerivationAdapter::typed_work_key(&estate_id,&source);let result=derivations.accepted(&work).unwrap().unwrap();
    let (mut b,bh,_bstore,backing)=peer(&root.join("receiver.sqlite"));let declaration=crate::hydration::replication_schema();
    for table in ["nodes","drawers","kg_facts","derivation_results","derivation_result_parts","fact_derivation_bindings","kg_fact_canonical_values"]{
        let decl=declaration.tables.iter().find(|t|t.name==table).unwrap();for mut row in storage.row_store().query(table,None,&[],None,None).unwrap(){for column in &decl.generated_columns{row.values.remove(&column.name);}backing.row_store().upsert(table,row.values,&decl.primary_key).unwrap();}
    }
    let policies=DerivationReceiverPolicies::new(vec![DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,&work.target_policy_revision,BTreeMap::from([(result.quality_profile_id.clone(),1)]))],vec![]);
    assert_eq!(b.accept_transferred_derivation(&bh,&result.result_id,&policies,NOW).unwrap(),DerivationDisposition::Accepted);
    let mut q=query(&source.id);q.predicate_ids=vec!["instructed".into()];let page=b.query_facts(&bh,&q,None).unwrap();assert_eq!(page.facts.len(),1);assert_eq!(page.facts[0].canonical_value.payload_version,2);
    let saved:SourceAttributionProof=serde_json::from_value(page.facts[0].canonical_value.source_attribution_proof.clone().unwrap()).unwrap();assert_eq!(saved,proof);assert!(b.registered_fact_extractor(&bh).is_none());
    b.close(&bh).unwrap();drop(b);drop(_bstore);drop(backing);let(b,bh,_,_)=peer(&root.join("receiver.sqlite"));assert_eq!(b.query_facts(&bh,&q,None).unwrap().facts.len(),1);
}

/// The occupation template with its v3 projection block, digest "test".
fn occupation_library()->FactTemplateLibrary {
    FactTemplateLibrary::new(vec![serde_json::from_str(r#"{"schema_version":2,"template":"occupation","parent":"Routine Activities","shape":"factoid","bit":9,"fields":["subject","value","qualifier"],"field_types":{"subject":"string","value":"string","qualifier":"string"},"required_fields":["subject","value"],"variants":{},"slot_map":{"subject":["subject"],"value":["role","employer"],"qualifier":["employer"]},"fixed":{},"extras":[],"projection":{"subject":["subject"],"predicates":[{"predicate":"works_at","object":"qualifier"},{"predicate":"has_role","object":"value"}]}}"#).unwrap()],"test".into()).unwrap()
}

#[test]
fn selected_template_secondary_fields_survive_same_triple_grounding_and_storage_value() {
    let library=occupation_library();
    let text="Jane is an engineer and manager at Acme.";
    let span=FactSourceSpan{start:0,end:text.chars().count(),start_utf8_byte:0,end_utf8_byte:text.len()};
    let request=FactExtractionRequest{source_id:"source".into(),source_digest:"digest".into(),source_text:text.into(),eligible_source_spans:vec![span.clone()],maximum_facts:8};
    let spec=FactExtractorModelSpec{provider_id:"test".into(),model_id:"tiny".into(),model_version:"1".into(),schema_version:"selector".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:1000,maximum_facts_per_source:8};
    let pairs=["engineer","manager"].into_iter().map(|role|{
        let payload=FactTemplatePayload{template:"occupation".into(),variant:None,parent:"Routine Activities".into(),fields:BTreeMap::from([("subject".into(),"Jane".into()),("qualifier".into(),"Acme".into()),("value".into(),role.into())]),conversation_date:Some("2026-09-26".into()),speaker:None,source_row_id:"source#0".into(),library_digest:"test".into(),bit:Some(9),confidence:None,finder_confidence:None};
        ShapedFactCandidate{candidate:FactCandidate{subject:"Jane".into(),predicate:"works_at".into(),object:"Acme".into(),evidence_quote:text.into(),confidence:0.5,assertion_kind:FactAssertionKind::Asserted,search_aliases:vec![],source_attribution_proof:None},canonical_value:template_canonical(payload,&library).unwrap(),judge_source:Default::default()}
    }).collect::<Vec<_>>();
    let result=ShapedFactResult{response:FactExtractionResponse{source_digest:"digest".into(),provider_id:"test".into(),model_id:"tiny".into(),model_version:"1".into(),schema_version:"selector".into(),candidates:pairs.iter().map(|p|p.candidate.clone()).collect()},canonical_candidates:pairs.clone(),coverage:FactShapeCoverage{requested_shape_ids:vec!["work".into()],covered_spans_by_shape:BTreeMap::from([("work".into(),vec![span.clone()])]),unsupported_shape_ids:vec![],unattempted_shape_ids:vec![],complete:true},rejected_reasons:vec![],outcome:ShapedFactOutcome::CompleteWithResults,stop_reason:None};
    let mut progress=TypedFactProgress::default();
    progress.append(&result,&[],None,&request,&FactSourceChunk{text:text.into(),span:span.clone()},&spec,Some(&library),&["work".into()]).unwrap();
    assert_eq!(progress.candidates.len(),2);
    // A template value is checked against the extractor's library; without one it is refused.
    let mut unguarded=TypedFactProgress::default();
    assert!(unguarded.append(&result,&[],None,&request,&FactSourceChunk{text:text.into(),span},&spec,None,&["work".into()]).is_err());
    assert_ne!(FactDerivationAdapter::canonical_identity(&pairs[0].canonical_value).unwrap(),FactDerivationAdapter::canonical_identity(&pairs[1].canonical_value).unwrap());
    let stored=FactDerivationAdapter::stored_canonical_value(&pairs[1].canonical_value,locus_kit::kg_fact_operational::KGAssertionKind::Asserted).unwrap();
    assert_eq!(stored.template_payload.as_ref().unwrap().fields["value"],"manager");
    // ADR-037: the stored fact's mask is the payload's library bit; a payload
    // with no library bit records none.
    assert_eq!(FactDerivationAdapter::template_bitmap(&pairs[0].canonical_value),1<<9);
    let mut legacy=pairs[0].canonical_value.template_payload.clone().unwrap();legacy.bit=None;
    assert_eq!(FactDerivationAdapter::template_bitmap(&template_canonical(legacy,&library).unwrap()),0);
    let mut bad=pairs[0].canonical_value.template_payload.clone().unwrap();bad.fields.insert("value".into(),"invented".into());
    assert!(!FactDerivationAdapter::validates_canonical(&pairs[0].candidate,&template_canonical(bad,&library).unwrap(),text,Some(&library)));
}

/// The receiver compares the stored template payload whole: a stored
/// confidence the artifact does not carry is refused, by the comparison and
/// through a second device's receiver acceptance.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_received_fact_rows_refuse_an_altered_template_confidence() {
    use locus_kit::{fact_enumeration::FactCanonicalValueStore,kg_fact_operational::KGAssertionKind};
    let root=ScratchDir::new("template-payload");
    let (a,ah,astore,storage)=peer(&root.join("producer.sqlite"));
    let source=a.capture(&ah,CaptureFrame::new(TEXT,CaptureChannel::Typed,"typed-fixture",LatticeAnchor::udc("500"),"test","test-v1"),NOW).unwrap();
    let source=astore.get_drawer(&source.id).unwrap().unwrap();
    let spec=FactExtractorModelSpec {provider_id:"controlled".into(),model_id:"typed".into(),model_version:"1".into(),schema_version:"canonical-facts-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:1024,maximum_facts_per_source:8};
    FactExtractorModelStore::new(storage.clone()).upsert_preserving_completed(&FactExtractorModelRow::new("controlled-typed".into(),spec.provider_id.clone(),spec.model_id.clone(),spec.model_version.clone(),spec.schema_version.clone(),"specializedModel".into(),1024,8,true),true).unwrap();
    let quote="Ada's birthday is June 20";let start=TEXT.find(quote).unwrap();let end=start+quote.len();
    let raw=FactCandidate {source_attribution_proof:None,subject:"Ada".into(),predicate:"birthday_on".into(),object:"June 20".into(),evidence_quote:quote.into(),confidence:0.99,assertion_kind:FactAssertionKind::Asserted,search_aliases:vec![]};
    let value=CanonicalFactNormalizer::normalize(CanonicalFactInput {candidate:&raw,polarity:CanonicalFactPolarity::Positive,modality:CanonicalFactModality::Factual,attribution:None}).unwrap();
    let progress=TypedFactProgress {covered_ranges:vec![SourceByteRange::new(0,TEXT.len() as i64)],candidates:vec![TypedFactCandidate {candidate:GroundedFactCandidate {source_attribution_proof:None,subject:raw.subject.clone(),predicate:raw.predicate.clone(),object:raw.object.clone(),evidence_quote:raw.evidence_quote.clone(),evidence_span:FactSourceSpan {start,end,start_utf8_byte:start,end_utf8_byte:end},confidence:raw.confidence,assertion_kind:raw.assertion_kind,search_aliases:vec![],search_projection:String::new()},canonical_value:value,judge_source:Default::default()}],..Default::default()};
    let mut fact=KGFact::new(uuid::Uuid::new_v4().to_string(),raw.subject.clone(),raw.predicate.clone(),raw.object.clone(),source.id.clone(),NOW);
    fact.evidence_quote=quote.into();fact.evidence_start=start as i64;fact.evidence_end=end as i64;fact.evidence_start_utf8_byte=start as i64;fact.evidence_end_utf8_byte=end as i64;
    fact.source_digest=DerivationIdentity::content_digest(TEXT);fact.extractor_provider_id=spec.provider_id.clone();fact.extractor_model_id=spec.model_id.clone();fact.extractor_model_version=spec.model_version.clone();fact.extraction_schema_version=spec.schema_version.clone();
    let estate_id=uuid::Uuid::from_bytes(ah.estate_uuid).to_string();let derivations=DerivationStore::new(storage.clone());
    assert_eq!(FactDerivationAdapter::publish_typed_with_profile(&estate_id,&source,"controlled-typed",&spec,None,std::slice::from_ref(&fact),&progress,a.estate_for(&ah).unwrap(),&derivations,NOW,None,None).unwrap(),Some(1));
    let work=FactDerivationAdapter::typed_work_key(&estate_id,&source);
    let result=derivations.accepted(&work).unwrap().unwrap();
    let policy=DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,&work.target_policy_revision,BTreeMap::from([(result.quality_profile_id.clone(),1)]));
    let snapshot=DerivationSourceSnapshot::new(work.source_revision.clone(),TEXT,true,true);
    let validate=|_:&DerivationResult,_:&BTreeMap<String,Vec<u8>>,_:&DerivationSourceSnapshot| Ok(true);
    let prepared=derivations.prepare(&result.result_id,Some(&snapshot),&policy,Some(&validate)).unwrap().prepared.unwrap();
    let rows=storage.row_store();
    assert!(crate::derivation_receiver::received_fact_rows(&result,&prepared.artifacts,rows.as_ref()).unwrap(),"the published rows match");
    let mut payload:serde_json::Value=serde_json::from_slice(&prepared.artifacts["canonical-facts-v1"]).unwrap();
    let original:CanonicalFactValue=serde_json::from_value(payload["canonicalValues"][&fact.id].clone()).unwrap();
    let templated=|confidence:f64| { let mut value=original.clone(); value.payload_version=3;
        value.template_payload=Some(FactTemplatePayload {template:"birthday".into(),variant:None,parent:"Personal".into(),
            fields:BTreeMap::from([("subject".into(),"Ada".into())]),conversation_date:None,speaker:None,source_row_id:"source#0".into(),
            library_digest:"lib".into(),bit:Some(3),confidence:Some(confidence),finder_confidence:Some(0.8)}); value };
    payload["canonicalValues"][&fact.id]=serde_json::to_value(templated(0.91)).unwrap();
    let artifacts=BTreeMap::from([("canonical-facts-v1".to_string(),serde_json::to_vec(&payload).unwrap())]);
    // The stored row carries the artifact's payload: the comparison passes.
    FactCanonicalValueStore::insert(rows.as_ref(),&fact.id,&FactDerivationAdapter::stored_canonical_value(&templated(0.91),KGAssertionKind::Asserted).unwrap()).unwrap();
    assert!(crate::derivation_receiver::received_fact_rows(&result,&artifacts,rows.as_ref()).unwrap());
    // Only the stored confidence differs: refused.
    FactCanonicalValueStore::insert(rows.as_ref(),&fact.id,&FactDerivationAdapter::stored_canonical_value(&templated(0.99),KGAssertionKind::Asserted).unwrap()).unwrap();
    assert!(!crate::derivation_receiver::received_fact_rows(&result,&artifacts,rows.as_ref()).unwrap());
    // Through the receiver on a second device: the transferred result waits
    // while its stored value carries a template confidence the artifact does
    // not, and is accepted once the stored value matches the artifact.
    FactCanonicalValueStore::insert(rows.as_ref(),&fact.id,&FactDerivationAdapter::stored_canonical_value(&original,KGAssertionKind::Asserted).unwrap()).unwrap();
    let (b,bh,_bstore,backing)=peer(&root.join("receiver.sqlite"));
    let declaration=crate::hydration::replication_schema();
    for table in ["nodes","drawers","kg_facts","derivation_results","derivation_result_parts","fact_derivation_bindings","kg_fact_canonical_values"] {
        let decl=declaration.tables.iter().find(|t|t.name==table).unwrap();
        for mut row in storage.row_store().query(table,None,&[],None,None).unwrap() {
            for column in &decl.generated_columns {row.values.remove(&column.name);}
            backing.row_store().upsert(table,row.values,&decl.primary_key).unwrap();
        }
    }
    let policies=DerivationReceiverPolicies::new(vec![policy],vec![]);
    FactCanonicalValueStore::insert(backing.row_store().as_ref(),&fact.id,&FactDerivationAdapter::stored_canonical_value(&templated(0.99),KGAssertionKind::Asserted).unwrap()).unwrap();
    assert_eq!(b.accept_transferred_derivation(&bh,&result.result_id,&policies,NOW).unwrap(),DerivationDisposition::Waiting,
        "a stored template confidence the artifact does not carry is never accepted");
    FactCanonicalValueStore::insert(backing.row_store().as_ref(),&fact.id,&FactDerivationAdapter::stored_canonical_value(&original,KGAssertionKind::Asserted).unwrap()).unwrap();
    assert_eq!(b.accept_transferred_derivation(&bh,&result.result_id,&policies,NOW).unwrap(),DerivationDisposition::Accepted);
}

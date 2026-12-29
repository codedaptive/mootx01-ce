// codechi:test rit
//! Typed publication: own receipt checks, a state change during inference, and artifact
//! metadata acceptance on a receiver and a historical source.
//! Over 150 lines: the tests of typed publication; the conversion splits a test file only past 300 lines.

use super::*;
use super::test_support::*;

/// The typed publisher checks its own receipts: a result whose exclusion reason
/// cites a qualification receipt this device has not accepted is refused, so
/// nothing is published and no pointer names it; the same coverage without the
/// citation publishes.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_typed_publication_refuses_an_unaccepted_cited_receipt() {
    let root=ScratchDir::new("typed-fact-own-receipts");
    let (a,ah,_astore,storage)=peer(&root.join("producer.sqlite"));
    let text="Ada's birthday is June 20.";
    let source=a.capture(&ah,CaptureFrame::new(text,CaptureChannel::Typed,"typed-fixture",LatticeAnchor::udc("500"),"test","test-v1"),NOW).unwrap();
    let spec=FactExtractorModelSpec {provider_id:"controlled".into(),model_id:"typed".into(),model_version:"1".into(),schema_version:"canonical-facts-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:1024,maximum_facts_per_source:8};
    FactExtractorModelStore::new(storage.clone()).upsert_preserving_completed(&FactExtractorModelRow::new("controlled-typed".into(),spec.provider_id.clone(),spec.model_id.clone(),spec.model_version.clone(),spec.schema_version.clone(),"specializedModel".into(),1024,8,true),true).unwrap();
    let estate_id=uuid::Uuid::from_bytes(ah.estate_uuid).to_string();let derivations=DerivationStore::new(storage.clone());
    let work=FactDerivationAdapter::typed_work_key(&estate_id,&source);
    let mut citing=TypedFactProgress {covered_ranges:vec![SourceByteRange::new(0,text.len() as i64)],..Default::default()};
    citing.qualified_excluded_shapes.insert("ab".repeat(32),vec![FactShapeCatalog::SHAPES[0].id.to_string()]);
    assert!(citing.coverage().reason.is_some());
    assert!(FactDerivationAdapter::publish_typed_with_profile(&estate_id,&source,"controlled-typed",&spec,None,&[],&citing,a.estate_for(&ah).unwrap(),&derivations,NOW,None,None).is_err(),
        "a result citing a receipt not accepted here is refused");
    assert!(derivations.accepted(&work).unwrap().is_none(),"nothing invalid is published");
    let plain=TypedFactProgress {covered_ranges:vec![SourceByteRange::new(0,text.len() as i64)],..Default::default()};
    FactDerivationAdapter::publish_typed_with_profile(&estate_id,&source,"controlled-typed",&spec,None,&[],&plain,a.estate_for(&ah).unwrap(),&derivations,NOW+1,None,None).unwrap();
    assert_eq!(derivations.accepted(&work).unwrap().unwrap().outcome,DerivationOutcome::CompleteEmpty,
        "the same coverage without the citation publishes");
}

/// The typed publication closure leaves the state field out of its access
/// check: a source moved inside the active cluster (here contested) between
/// staging and publication still publishes, while the trust
/// re-grade below still refuses. The committed artifact is staged from the
/// guarded (contested) row, so it matches the stored rows bit for bit and a
/// receiver accepts its transfer.
#[test]
// slow: the first coordinator capture writes SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn sqlite_typed_publication_admits_a_state_change_during_inference() {
    let root=ScratchDir::new("typed-fact-sqlite");
    let (a,ah,astore,storage)=peer(&root.join("producer.sqlite"));
    let source=a.capture(&ah,CaptureFrame::new(TEXT,CaptureChannel::Typed,"typed-fixture",LatticeAnchor::udc("500"),"test","test-v1"),NOW).unwrap();
    a.mutate_at(&ah,&source.id,MutationKind::Confirm,None,NOW).unwrap();
    let source=astore.get_drawer(&source.id).unwrap().unwrap();assert_ne!(source.provenance,0);
    let spec=FactExtractorModelSpec {provider_id:"controlled".into(),model_id:"typed".into(),model_version:"1".into(),schema_version:"canonical-facts-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:1024,maximum_facts_per_source:8};
    FactExtractorModelStore::new(storage.clone()).upsert_preserving_completed(&FactExtractorModelRow::new("controlled-typed".into(),spec.provider_id.clone(),spec.model_id.clone(),spec.model_version.clone(),spec.schema_version.clone(),"specializedModel".into(),1024,8,true),true).unwrap();
    let mut progress=TypedFactProgress {covered_ranges:vec![SourceByteRange::new(0,TEXT.len() as i64)],..Default::default()};
    let mut facts=Vec::new();
    for (predicate,object,quote) in [("birthday_on","June 20","Ada's birthday is June 20"),("lives_in","Paris","Ada lives in Paris")] {
        let start=TEXT.find(quote).unwrap();let end=start+quote.len();
        let raw=FactCandidate { source_attribution_proof: None,subject:"Ada".into(),predicate:predicate.into(),object:object.into(),evidence_quote:quote.into(),confidence:0.99,assertion_kind:FactAssertionKind::Asserted,search_aliases:vec![]};
        let value=CanonicalFactNormalizer::normalize(CanonicalFactInput {candidate:&raw,polarity:CanonicalFactPolarity::Positive,modality:CanonicalFactModality::Factual,attribution:None}).unwrap();
        progress.candidates.push(TypedFactCandidate {candidate:GroundedFactCandidate { source_attribution_proof: None,subject:raw.subject.clone(),predicate:raw.predicate.clone(),object:raw.object.clone(),evidence_quote:raw.evidence_quote.clone(),evidence_span:FactSourceSpan {start,end,start_utf8_byte:start,end_utf8_byte:end},confidence:raw.confidence,assertion_kind:raw.assertion_kind,search_aliases:vec![],search_projection:String::new()},canonical_value:value,judge_source:Default::default()});
        let mut fact=KGFact::new(uuid::Uuid::new_v4().to_string(),raw.subject,raw.predicate,raw.object,source.id.clone(),NOW);
        fact.evidence_quote=quote.into();fact.evidence_start=start as i64;fact.evidence_end=end as i64;fact.evidence_start_utf8_byte=start as i64;fact.evidence_end_utf8_byte=end as i64;
        fact.source_digest=DerivationIdentity::content_digest(TEXT);fact.extractor_provider_id=spec.provider_id.clone();fact.extractor_model_id=spec.model_id.clone();fact.extractor_model_version=spec.model_version.clone();fact.extraction_schema_version=spec.schema_version.clone();facts.push(fact);
    }
    let estate_id=uuid::Uuid::from_bytes(ah.estate_uuid).to_string();let derivations=DerivationStore::new(storage.clone());
    a.mutate_at(&ah,&source.id,MutationKind::Contest,None,NOW).unwrap();
    assert_eq!(astore.get_drawer(&source.id).unwrap().unwrap().state(),locus_kit::adjectives::State::Contested);
    assert_eq!(FactDerivationAdapter::publish_typed_with_profile(&estate_id,&source,"controlled-typed",&spec,None,&facts,&progress,a.estate_for(&ah).unwrap(),&derivations,NOW,None,None).unwrap(),Some(2));
    assert_eq!(unaccepted_fact_results(&storage,&source.id),0,"the declined attempt's staged result is discarded once the re-stage publishes");
    let stored=astore.kg_facts_for_drawer(&source.id).unwrap();assert_eq!(stored.len(),2);
    let current=astore.get_drawer(&source.id).unwrap().unwrap();
    let work=FactDerivationAdapter::typed_work_key(&estate_id,&current);
    let result=derivations.accepted(&work).unwrap().unwrap();
    let policy=DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,&work.target_policy_revision,BTreeMap::from([(result.quality_profile_id.clone(),1)]));
    let snapshot=DerivationSourceSnapshot::new(work.source_revision.clone(),TEXT,true,true);
    let validate=|_:&DerivationResult,_:&BTreeMap<String,Vec<u8>>,_:&DerivationSourceSnapshot| Ok(true);
    let prepared=derivations.prepare(&result.result_id,Some(&snapshot),&policy,Some(&validate)).unwrap().prepared.unwrap();
    let payload:serde_json::Value=serde_json::from_slice(&prepared.artifacts["canonical-facts-v1"]).unwrap();
    let staged=payload["facts"].as_array().unwrap();
    assert_eq!(staged.len(),2);
    for fact in staged {
        let row=stored.iter().find(|row|fact["id"]==row.id.as_str()).unwrap();
        let (adjective,provenance)=(fact["adjectiveBitmap"].as_i64().unwrap(),fact["provenanceBitmap"].as_i64().unwrap());
        assert_eq!((adjective,provenance),(row.adjective_bitmap,row.provenance_bitmap),
            "the artifact and the stored row agree bit for bit, state field included");
        assert_eq!(adjective & 63,locus_kit::adjectives::State::Contested.raw_value());
    }
    let (b,bh,bstore,backing)=peer(&root.join("receiver.sqlite"));
    let declaration=crate::hydration::replication_schema();
    for table in ["nodes","drawers","kg_facts","derivation_results","derivation_result_parts","fact_derivation_bindings","kg_fact_canonical_values"] {
        let decl=declaration.tables.iter().find(|t|t.name==table).unwrap();
        for mut row in storage.row_store().query(table,None,&[],None,None).unwrap() {
            for column in &decl.generated_columns {row.values.remove(&column.name);}
            backing.row_store().upsert(table,row.values,&decl.primary_key).unwrap();
        }
    }
    let policies=DerivationReceiverPolicies::new(vec![policy],vec![]);
    assert_eq!(b.accept_transferred_derivation(&bh,&result.result_id,&policies,NOW).unwrap(),DerivationDisposition::Accepted);
    assert_eq!(b.query_facts(&bh,&query(&source.id),None).unwrap().facts.len(),2);
    assert_eq!(bstore.kg_facts_for_drawer(&source.id).unwrap().len(),2);
}

#[test]
// slow: typed publication and historical-source validation span producer, receiver and reopened SQLite estates.
fn sqlite_typed_artifact_metadata_acceptance_and_historical_source() {
    let root=ScratchDir::new("typed-fact-sqlite");
    let (a,ah,astore,storage)=peer(&root.join("producer.sqlite"));
    let source=a.capture(&ah,CaptureFrame::new(TEXT,CaptureChannel::Typed,"typed-fixture",LatticeAnchor::udc("500"),"test","test-v1"),NOW).unwrap();
    a.mutate_at(&ah,&source.id,MutationKind::Confirm,None,NOW).unwrap();
    let source=astore.get_drawer(&source.id).unwrap().unwrap();assert_ne!(source.provenance,0);
    let spec=FactExtractorModelSpec {provider_id:"controlled".into(),model_id:"typed".into(),model_version:"1".into(),schema_version:"canonical-facts-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:1024,maximum_facts_per_source:8};
    FactExtractorModelStore::new(storage.clone()).upsert_preserving_completed(&FactExtractorModelRow::new("controlled-typed".into(),spec.provider_id.clone(),spec.model_id.clone(),spec.model_version.clone(),spec.schema_version.clone(),"specializedModel".into(),1024,8,true),true).unwrap();
    let mut progress=TypedFactProgress {covered_ranges:vec![SourceByteRange::new(0,TEXT.len() as i64)],..Default::default()};
    let mut facts=Vec::new();
    for (predicate,object,quote) in [("birthday_on","June 20","Ada's birthday is June 20"),("lives_in","Paris","Ada lives in Paris")] {
        let start=TEXT.find(quote).unwrap();let end=start+quote.len();
        let raw=FactCandidate { source_attribution_proof: None,subject:"Ada".into(),predicate:predicate.into(),object:object.into(),evidence_quote:quote.into(),confidence:0.99,assertion_kind:FactAssertionKind::Asserted,search_aliases:vec![]};
        let value=CanonicalFactNormalizer::normalize(CanonicalFactInput {candidate:&raw,polarity:CanonicalFactPolarity::Positive,modality:CanonicalFactModality::Factual,attribution:None}).unwrap();
        progress.candidates.push(TypedFactCandidate {candidate:GroundedFactCandidate { source_attribution_proof: None,subject:raw.subject.clone(),predicate:raw.predicate.clone(),object:raw.object.clone(),evidence_quote:raw.evidence_quote.clone(),evidence_span:FactSourceSpan {start,end,start_utf8_byte:start,end_utf8_byte:end},confidence:raw.confidence,assertion_kind:raw.assertion_kind,search_aliases:vec![],search_projection:String::new()},canonical_value:value,judge_source:Default::default()});
        let mut fact=KGFact::new(uuid::Uuid::new_v4().to_string(),raw.subject,raw.predicate,raw.object,source.id.clone(),NOW);
        fact.evidence_quote=quote.into();fact.evidence_start=start as i64;fact.evidence_end=end as i64;fact.evidence_start_utf8_byte=start as i64;fact.evidence_end_utf8_byte=end as i64;
        fact.source_digest=DerivationIdentity::content_digest(TEXT);fact.extractor_provider_id=spec.provider_id.clone();fact.extractor_model_id=spec.model_id.clone();fact.extractor_model_version=spec.model_version.clone();fact.extraction_schema_version=spec.schema_version.clone();facts.push(fact);
    }
    let estate_id=uuid::Uuid::from_bytes(ah.estate_uuid).to_string();let derivations=DerivationStore::new(storage.clone());
    a.mutate_at(&ah,&source.id,MutationKind::CorrectTrust(locus_kit::adjectives::Trust::Derived),None,NOW).unwrap();
    assert!(FactDerivationAdapter::publish_typed_with_profile(&estate_id,&source,"controlled-typed",&spec,None,&facts,&progress,a.estate_for(&ah).unwrap(),&derivations,NOW,None,None).is_err(),"metadata race must not accept an artifact with stale access policy");
    assert!(astore.kg_facts_for_drawer(&source.id).unwrap().is_empty());
    let source=astore.get_drawer(&source.id).unwrap().unwrap();
    let work=FactDerivationAdapter::typed_work_key(&estate_id,&source);
    let mut partial=progress.clone();partial.covered_ranges.clear();partial.candidates.truncate(1);
    assert_eq!(FactDerivationAdapter::publish_typed_with_profile(&estate_id,&source,"controlled-typed",&spec,None,&facts[..1],&partial,a.estate_for(&ah).unwrap(),&derivations,NOW,None,None).unwrap(),Some(1));
    let earlier=derivations.accepted(&work).unwrap().unwrap();
    partial.candidates=progress.candidates.clone();
    assert_eq!(FactDerivationAdapter::publish_typed_with_profile(&estate_id,&source,"controlled-typed",&spec,None,&facts,&partial,a.estate_for(&ah).unwrap(),&derivations,NOW+1,None,None).unwrap(),Some(1));
    let larger=derivations.accepted(&work).unwrap().unwrap();
    assert_eq!(larger.outcome,DerivationOutcome::Partial);
    let policy=DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,&work.target_policy_revision,BTreeMap::from([(larger.quality_profile_id.clone(),1)]));
    let snapshot=DerivationSourceSnapshot::new(work.source_revision.clone(),TEXT,true,true);
    let validate=|_:&DerivationResult,artifacts:&BTreeMap<String,Vec<u8>>,_:&DerivationSourceSnapshot| {
        Ok(artifacts.get("canonical-facts-v1").is_some_and(|bytes|
            serde_json::from_slice::<serde_json::Value>(bytes).ok().and_then(|v|v.get("facts").and_then(|f|f.as_array()).map(Vec::len))==Some(1)))
    };
    let prepared=derivations.prepare(&earlier.result_id,Some(&snapshot),&policy,Some(&validate)).unwrap().prepared.unwrap();
    assert_eq!(DerivationStore::commit(&prepared,&snapshot,storage.row_store().as_ref()).unwrap(),DerivationDisposition::Retained,
        "a late smaller partial receipt must not hide the accumulated facts");
    assert_eq!(derivations.accepted(&work).unwrap().unwrap().result_id,larger.result_id);
    assert_eq!(a.query_facts(&ah,&query(&source.id),None).unwrap().facts.len(),2);
    assert_eq!(FactDerivationAdapter::publish_typed_with_profile(&estate_id,&source,"controlled-typed",&spec,None,&facts,&progress,a.estate_for(&ah).unwrap(),&derivations,NOW+2,None,None).unwrap(),Some(0));
    let result=derivations.accepted(&work).unwrap().unwrap();
    let stored=astore.kg_facts_for_drawer(&source.id).unwrap();assert_eq!(stored.len(),2);
    assert!(stored.iter().all(|f|f.provenance_bitmap==source.provenance));
    let (mut b,bh,bstore,backing)=peer(&root.join("receiver.sqlite"));
    let declaration=crate::hydration::replication_schema();
    for table in ["nodes","drawers","kg_facts","derivation_results","derivation_result_parts","fact_derivation_bindings","kg_fact_canonical_values"] {
        let decl=declaration.tables.iter().find(|t|t.name==table).unwrap();
        for mut row in storage.row_store().query(table,None,&[],None,None).unwrap() {
            for column in &decl.generated_columns {row.values.remove(&column.name);}
            backing.row_store().upsert(table,row.values,&decl.primary_key).unwrap();
        }
    }
    assert!(bstore.kg_facts_for_drawer(&source.id).unwrap().is_empty());
    let policies=DerivationReceiverPolicies::new(vec![DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,&work.target_policy_revision,BTreeMap::from([(result.quality_profile_id.clone(),1)]))],vec![]);
    // Even when the claim and binding match, altered immutable metadata must
    // not be accepted as the artifact received from the producer.
    let fact_id = &stored[0].id;
    let fact_filter = StoragePredicate::Eq(Column::new("kg_facts", "id"), TypedValue::Text(fact_id.clone()));
    backing.row_store().update("kg_facts", BTreeMap::from([
        ("filedAt".into(), TypedValue::Timestamp(stored[0].filed_at + 1000))]), &fact_filter).unwrap();
    assert!(!matches!(b.accept_transferred_derivation(&bh,&result.result_id,&policies,NOW).unwrap(),
        DerivationDisposition::Accepted | DerivationDisposition::Retained));
    assert!(bstore.kg_facts_for_drawer(&source.id).unwrap().is_empty());
    backing.row_store().update("kg_facts", BTreeMap::from([
        ("filedAt".into(), TypedValue::Timestamp(stored[0].filed_at))]), &fact_filter).unwrap();
    assert_eq!(b.accept_transferred_derivation(&bh,&result.result_id,&policies,NOW).unwrap(),DerivationDisposition::Accepted);
    assert_eq!(b.query_facts(&bh,&query(&source.id),None).unwrap().facts.len(),2);
    assert!(b.registered_fact_extractor(&bh).is_none());
    b.mutate_at(&bh,&source.id,MutationKind::Supersede,None,NOW).unwrap();
    let page=b.query_facts(&bh,&query(&source.id),None).unwrap();assert_eq!(page.facts.len(),2);
    assert!(page.facts.iter().all(|f|f.source.current_state==FactSourceState::Superseded));
    b.close(&bh).unwrap();drop(b);drop(bstore);drop(backing);
    let (b,bh,bstore,backing)=peer(&root.join("receiver.sqlite"));
    assert_eq!(b.query_facts(&bh,&query(&source.id),None).unwrap().facts.len(),2);
    backing.row_store().update("drawers",BTreeMap::from([("content".into(),TypedValue::Text(TEXT.replace("June 20","June 21")))]),&StoragePredicate::Eq(Column::new("drawers","id"),TypedValue::Text(source.id.clone()))).unwrap();
    assert!(bstore.kg_facts_for_drawer(&source.id).unwrap().is_empty());
    assert!(!matches!(b.accept_transferred_derivation(&bh,&result.result_id,&policies,NOW).unwrap(),DerivationDisposition::Accepted|DerivationDisposition::Retained));
    assert!(b.query_facts(&bh,&query(&source.id),None).unwrap().facts.is_empty());
}

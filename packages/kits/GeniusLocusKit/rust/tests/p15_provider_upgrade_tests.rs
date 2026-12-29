// codechi:test rit
use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};
use fact_extraction_kit::*;
use genius_locus_kit::{EstateCoordinator,handle::EstateHandle,preferred_worker::*,preferred_worker_control::*,derivations::*};
use locus_kit::{drawer_operational::CaptureChannel,drawer_store::DrawerStore,drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor,OwnerCredentials},frames::CaptureFrame};
use locus_kit::drawer::Drawer;
const NOW:i64=1_700_000_000_000;
struct Extractor {calls:AtomicUsize,spec:FactExtractorModelSpec,reject:bool}
impl FactExtractor for Extractor {
    fn spec(&self)->&FactExtractorModelSpec {&self.spec}
    fn extract(&self,request:&FactExtractionRequest)->Result<FactExtractionResponse,FactExtractionError> {
        self.calls.fetch_add(1,Ordering::SeqCst);
        if self.reject {return Err(FactExtractionError::InvalidRequest("rejected upgrade fixture".into()))}
        Ok(FactExtractionResponse {source_digest:request.source_digest.clone(),provider_id:self.spec.provider_id.clone(),
            model_id:self.spec.model_id.clone(),model_version:self.spec.model_version.clone(),schema_version:self.spec.schema_version.clone(),
            candidates:vec![FactCandidate { source_attribution_proof: None,subject:if request.source_text.starts_with("Jill") {"Jill"}else{"Jack"}.into(),
                predicate:"likes".into(),object:"tea".into(),evidence_quote:request.source_text.clone(),confidence:0.99,
                assertion_kind:FactAssertionKind::Asserted,search_aliases:vec![]}]})
    }
}
fn spec(model:&str)->FactExtractorModelSpec {FactExtractorModelSpec {provider_id:"fixture".into(),model_id:model.into(),model_version:"1".into(),
    schema_version:"kgfact-extraction-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:16000,maximum_facts_per_source:8}}
fn extractor(model:&str,reject:bool)->Arc<Extractor> {Arc::new(Extractor {calls:AtomicUsize::new(0),spec:spec(model),reject})}
// The workflow recipe activation records for `model`. It depends only on the
// base id, spec and extractor identity, so a scratch estate reveals it before
// the fixture estate activates that extractor.
fn recipe(model:&str)->String {
    let mut kit=EstateCoordinator::new();let store=Arc::new(InMemoryDrawerStore::new(NOW,None).unwrap());
    let handle=kit.open(store.clone() as Arc<dyn DrawerStore>,OwnerCredentials::new("recipe-probe"),0,100).unwrap();
    kit.activate_fact_extractor(extractor(model,false),model,&handle).unwrap();
    locus_kit::fact_extractor_model_store::FactExtractorModelStore::new(DrawerStore::storage(store.as_ref()).unwrap())
        .active().unwrap().unwrap().recipe_id
}
fn fixture()->(EstateCoordinator,EstateHandle,Arc<InMemoryDrawerStore>,Vec<Drawer>) {
    let mut kit=EstateCoordinator::new();let store=Arc::new(InMemoryDrawerStore::new(NOW,None).unwrap());
    let handle=kit.open(store.clone() as Arc<dyn DrawerStore>,OwnerCredentials::new("upgrade-fixture"),0,100).unwrap();
    let storage=DrawerStore::storage(store.as_ref()).unwrap();
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&PreferredWorkerStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    kit.permit_fact_extraction_for_testing(&handle,NOW).unwrap();
    let sources=["Jack likes tea.","Jill likes tea."].into_iter().map(|text|kit.capture(&handle,CaptureFrame::new(text,
        CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap()).collect();
    (kit,handle,store,sources)
}
fn configure(kit:&mut EstateCoordinator,handle:&EstateHandle,work:&WorkKey,rank:i64) {
    let catalog=vec![QualifiedWorkerProfile {task_id:"fact-extraction".into(),language:"en".into(),shape_ids:["legacy.extract_all".into()].into(),
        package_id:"old@1".into(),provider_recipe_id:recipe("old"),contract_version:1,quality_profile_id:FactDerivationAdapter::quality_profile_id(&spec("old")),rank:1},
        QualifiedWorkerProfile {task_id:"fact-extraction".into(),language:"en".into(),shape_ids:["legacy.extract_all".into()].into(),
        package_id:"new@1".into(),provider_recipe_id:recipe("new"),contract_version:1,quality_profile_id:"qualified-upgrade".into(),rank}];
    kit.configure_preferred_worker(handle,PreferredWorkerConfiguration {local_device_id:"local".into(),language:"en".into(),authorized_scope_ref:"scope".into(),
        catalog,resource_class:WorkerResourceClass::Desktop,policy:CoordinationPolicy::default()}).unwrap();
    let mut feature=FeaturePreference::enabled("fact-extraction");feature.upgrade_policy=ProviderUpgradePolicy {mode:ProviderUpgradeMode::SelectedSources,
        work_keys:vec![work.clone()],maximum_sources_per_batch:1};kit.set_feature_preference(handle,&feature, 0).unwrap();
}
#[test]
fn selected_source_replaces_only_after_acceptance_and_does_not_replay() {
    let (mut kit,handle,store,sources)=fixture();let old=extractor("old",false);let new=extractor("new",false);
    kit.activate_fact_extractor(old.clone(),"old",&handle).unwrap();kit.run_fact_extraction_batch(&handle,32,NOW).unwrap();
    let work=FactDerivationAdapter::work_key(&uuid::Uuid::from_bytes(handle.estate_uuid).to_string(),&sources[0]);
    let derivations=DerivationStore::new(DrawerStore::storage(store.as_ref()).unwrap());
    let before=derivations.accepted(&work).unwrap().unwrap();let old_facts=kit.recall_kg_facts(&handle).unwrap();assert_eq!(old_facts.len(),2);
    configure(&mut kit,&handle,&work,2);
    assert_eq!(kit.activate_fact_extractor(new.clone(),"new",&handle).unwrap(),0);
    assert_eq!(kit.prepare_provider_upgrade_batch(&handle,"fact-extraction",32,NOW).unwrap().len(),1);
    let waiting=kit.recall_kg_facts(&handle).unwrap();assert_eq!(waiting.iter().map(|f|&f.id).collect::<Vec<_>>(),old_facts.iter().map(|f|&f.id).collect::<Vec<_>>());
    assert_eq!(derivations.accepted(&work).unwrap().unwrap().result_id,before.result_id);
    assert_eq!(kit.run_fact_extraction_batch(&handle,32,NOW).unwrap().completed_sources,1);
    kit.run_fact_extraction_batch(&handle,32,NOW).unwrap();assert_eq!(new.calls.load(Ordering::SeqCst),1);
    assert_eq!(derivations.accepted(&work).unwrap().unwrap().quality_profile_id,"qualified-upgrade");
    let visible=kit.recall_kg_facts(&handle).unwrap();assert_eq!(visible.len(),2);
    assert!(visible.iter().any(|f|f.source_drawer_id==sources[1].id && f.extractor_model_id=="old"));
    assert_eq!(kit.provider_upgrade_owed_count(&handle,"fact-extraction").unwrap(),0);
}
#[test]
fn rejected_upgrade_keeps_old_public_facts_and_is_terminal() {
    let (mut kit,handle,store,sources)=fixture();kit.activate_fact_extractor(extractor("old",false),"old",&handle).unwrap();
    kit.run_fact_extraction_batch(&handle,32,NOW).unwrap();let work=FactDerivationAdapter::work_key(&uuid::Uuid::from_bytes(handle.estate_uuid).to_string(),&sources[0]);
    let derivations=DerivationStore::new(DrawerStore::storage(store.as_ref()).unwrap());let before=derivations.accepted(&work).unwrap().unwrap();
    let old_facts=kit.recall_kg_facts(&handle).unwrap();configure(&mut kit,&handle,&work,2);
    let new=extractor("new",true);kit.activate_fact_extractor(new.clone(),"new",&handle).unwrap();
    kit.run_fact_extraction_batch(&handle,32,NOW).unwrap();kit.run_fact_extraction_batch(&handle,32,NOW+3_600_000).unwrap();
    assert_eq!(new.calls.load(Ordering::SeqCst),1);assert_eq!(derivations.accepted(&work).unwrap().unwrap().result_id,before.result_id);
    let visible=kit.recall_kg_facts(&handle).unwrap();assert_eq!(visible.iter().map(|f|&f.id).collect::<Vec<_>>(),old_facts.iter().map(|f|&f.id).collect::<Vec<_>>());
    assert_eq!(kit.provider_upgrade_owed_count(&handle,"fact-extraction").unwrap(),0);
}
#[test]
fn equal_quality_and_disabled_policy_do_not_invoke_new_provider() {
    let (mut kit,handle,_,sources)=fixture();kit.activate_fact_extractor(extractor("old",false),"old",&handle).unwrap();
    kit.run_fact_extraction_batch(&handle,32,NOW).unwrap();let work=FactDerivationAdapter::work_key(&uuid::Uuid::from_bytes(handle.estate_uuid).to_string(),&sources[0]);
    configure(&mut kit,&handle,&work,1);let new=extractor("new",false);kit.activate_fact_extractor(new.clone(),"new",&handle).unwrap();
    kit.run_fact_extraction_batch(&handle,32,NOW).unwrap();configure(&mut kit,&handle,&work,2);
    kit.set_fact_extraction_enabled(&handle,false,0).unwrap();
    kit.run_fact_extraction_batch(&handle,32,NOW).unwrap();assert_eq!(new.calls.load(Ordering::SeqCst),0);
    let mut foreign=work.clone();foreign.source_revision.estate_id="foreign".into();
    assert!(ProviderUpgradePolicy {mode:ProviderUpgradeMode::SelectedSources,work_keys:vec![foreign],maximum_sources_per_batch:1}
        .validate(&work.task_id,&work.source_revision.estate_id).is_err());
}
#[test]
fn backward_compatible_policy_and_bounded_exact_revision_validation() {
    let old:FeaturePreference=serde_json::from_str(r#"{"taskId":"fact-extraction","enabled":true}"#).unwrap();assert_eq!(old.upgrade_policy.mode,ProviderUpgradeMode::Disabled);
    let work=WorkKey::new(SourceRevision::new("estate","source","digest","context"),"fact-extraction","recipe","catalog","policy");
    let mut policy=ProviderUpgradePolicy {mode:ProviderUpgradeMode::SelectedSources,work_keys:vec![work.clone(),work.clone()],maximum_sources_per_batch:1};
    assert!(policy.validate("fact-extraction","estate").is_err());policy.work_keys.pop();policy.maximum_sources_per_batch=33;
    assert!(policy.validate("fact-extraction","estate").is_err());policy.maximum_sources_per_batch=1;
    let mut feature=FeaturePreference::enabled("fact-extraction");feature.upgrade_policy=policy;
    let round_trip:FeaturePreference=serde_json::from_str(&serde_json::to_string(&feature).unwrap()).unwrap();assert_eq!(round_trip,feature);
}

use lattice_lib::lattice_scoring::*;
use genius_locus_kit::lattice_suggestion_adapter::{LatticeScorePolicy,LatticeSuggestionAdapter};
struct FilingScorer {calls:AtomicUsize,recipe:&'static str,profile:&'static str}
impl LatticeScorer for FilingScorer {
    fn package_id(&self)->&str {"filing-fixture"}
    fn provider_recipe_id(&self)->&str {self.recipe}
    fn policy_profile_id(&self)->&str {self.profile}
    fn supported_languages(&self)->std::collections::BTreeSet<String> {["en".into()].into()}
    fn label_limit(&self)->usize {14}
    fn input_limit(&self)->usize {4096}
    fn score(&self,request:&LatticeScoreRequest)->Result<LatticeScoreResult,String> {
        self.calls.fetch_add(1,Ordering::SeqCst);
        Ok(LatticeScoreResult::validate(request,self.package_id(),self.recipe,self.profile,
            vec![LatticeScore::new("600",0.91,LatticeScoreKind::Sigmoid),LatticeScore::new("500",0.12,LatticeScoreKind::Sigmoid)],
            request.catalog.labels.iter().map(|label|label.label_id.clone()).collect(),false))
    }
}
#[test]
fn filing_duty_consumes_selected_upgrade_without_hiding_previous_review() {
    let (mut kit,handle,_,sources)=fixture();
    let old=FilingScorer {calls:AtomicUsize::new(0),recipe:"old-filing",profile:"old-filing-quality"};
    let new=FilingScorer {calls:AtomicUsize::new(0),recipe:"new-filing",profile:"new-filing-quality"};
    let catalog=LatticeLabelCatalog {catalog_id:"upgrade-filing".into(),lattice_digest:"a".repeat(64),language:"en".into(),depth:1,
        labels:vec![LatticeLabel {code:"500".into(),label_id:"fdc:500".into(),descriptive_text:"Science".into(),hierarchy_path:vec!["000".into(),"500".into()]},
            LatticeLabel {code:"600".into(),label_id:"fdc:600".into(),descriptive_text:"Technology".into(),hierarchy_path:vec!["000".into(),"600".into()]}]};
    let policy=LatticeScorePolicy {catalog_id:catalog.catalog_id.clone(),policy_revision:"filing-v1".into(),
        quality_ranks:[(old.profile.into(),1),(new.profile.into(),2)].into(),minimum_score_by_profile:[(old.profile.into(),0.85),(new.profile.into(),0.85)].into()};
    kit.run_lattice_score_batch(&handle,&old,&catalog,&policy,32,NOW).unwrap();
    let ids:Vec<_>=sources.iter().map(|s|s.id.clone()).collect();let before=kit.review_lattice_scores(&handle,&ids,&catalog,&policy).unwrap();assert_eq!(before.len(),2);
    let work=LatticeSuggestionAdapter::work_key(LatticeSuggestionAdapter::source_revision(&uuid::Uuid::from_bytes(handle.estate_uuid).to_string(),&sources[0]),&policy);
    let profiles=[&old,&new].into_iter().enumerate().map(|(index,scorer)|QualifiedWorkerProfile {task_id:"lattice-score".into(),language:"en".into(),
        shape_ids:["fdc.filing".into()].into(),package_id:"filing-fixture".into(),provider_recipe_id:scorer.recipe.into(),contract_version:1,
        quality_profile_id:scorer.profile.into(),rank:index as i64+1}).collect();
    kit.configure_preferred_worker(&handle,PreferredWorkerConfiguration {local_device_id:"local".into(),language:"en".into(),authorized_scope_ref:"scope".into(),
        catalog:profiles,resource_class:WorkerResourceClass::Desktop,policy:CoordinationPolicy::default()}).unwrap();
    let mut feature=FeaturePreference::enabled("lattice-score");feature.upgrade_policy=ProviderUpgradePolicy {mode:ProviderUpgradeMode::SelectedSources,
        work_keys:vec![work],maximum_sources_per_batch:1};kit.set_feature_preference(&handle,&feature, 0).unwrap();
    let waiting=kit.review_lattice_scores(&handle,&ids,&catalog,&policy).unwrap();assert_eq!(waiting.iter().map(|s|&s.result_id).collect::<Vec<_>>(),before.iter().map(|s|&s.result_id).collect::<Vec<_>>());
    assert_eq!(kit.run_lattice_score_batch(&handle,&new,&catalog,&policy,32,NOW).unwrap().scored,1);
    kit.run_lattice_score_batch(&handle,&new,&catalog,&policy,32,NOW).unwrap();assert_eq!(new.calls.load(Ordering::SeqCst),1);
    let after=kit.review_lattice_scores(&handle,&ids,&catalog,&policy).unwrap();assert_eq!(after.len(),2);
    assert_eq!(after.iter().find(|s|s.source_id==sources[1].id).unwrap().result_id,before.iter().find(|s|s.source_id==sources[1].id).unwrap().result_id);
    assert_eq!(kit.provider_upgrade_owed_count(&handle,"lattice-score").unwrap(),0);
}

/// A selected typed work key filed under a typed revision this build no longer
/// files (a pre-2S21j Rust estate's `fact-catalog-v1:<digest>:qualified-exclusions-v3`)
/// is stale, as a key for edited content is: it is not current, so it is
/// neither owed nor prepared and the status count drains. The same selection
/// under the current typed revision, and the legacy key, are current. Swift twin: `P15ProviderUpgradeTests.selectionUnderARetiredTypedRevisionIsNotOwed`.
#[test]
// slow: fixture captures Jack and Jill through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn a_selection_under_a_retired_typed_revision_is_not_owed() {
    for (revision, current) in [(format!("fact-catalog-v1:{}:qualified-exclusions-v3", FactShapeCatalog::DIGEST), false),
                                (FactDerivationAdapter::typed_target_policy_revision(), true)] {
        let (mut kit,handle,store,sources)=fixture();
        let estate_id=uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
        let mut work=FactDerivationAdapter::typed_work_key(&estate_id,&sources[0]);
        work.target_policy_revision=revision.clone();
        let storage=DrawerStore::storage(store.as_ref()).unwrap();
        let derivations=DerivationStore::new(storage.clone());
        let shapes:Vec<String>=FactShapeCatalog::SHAPES.iter().map(|shape|shape.id.into()).collect();
        let n=sources[0].content.len() as i64;
        let result=DerivationResult::new(work.clone(),"local","old@1",recipe("old"),FactDerivationAdapter::quality_profile_id(&spec("old")),
            DerivationOutcome::CompleteEmpty,DerivationCoverage::new(shapes.clone(),shapes.iter().map(|s|(s.clone(),vec![SourceByteRange::new(0,n)])).collect(),
                vec![],true,None),vec![],NOW).unwrap();
        derivations.stage(&result).unwrap();
        let policy=DerivationAcceptancePolicy::new(&work.task_id,&work.semantic_recipe_id,&work.catalog_id,&work.target_policy_revision,
            std::collections::BTreeMap::from([(result.quality_profile_id.clone(),1)]));
        let snapshot=DerivationSourceSnapshot::new(work.source_revision.clone(),&sources[0].content,true,true);
        let prepared=derivations.prepare(&result.result_id,Some(&snapshot),&policy,None).unwrap().prepared.expect("ready");
        storage.transaction(persistence_kit::IsolationLevel::Serializable,&mut |tx| {
            assert_eq!(DerivationStore::commit(&prepared,&snapshot,tx.row_store().as_ref()).unwrap(),DerivationDisposition::Accepted);Ok(())
        }).unwrap();
        configure(&mut kit,&handle,&work,2);
        assert_eq!(kit.provider_upgrade_source_is_current(&handle,&work).unwrap(),current,"{revision}");
        if !current {
            assert_eq!(kit.provider_upgrade_owed_count(&handle,"fact-extraction").unwrap(),0,"{revision}");
            assert!(kit.prepare_provider_upgrade_batch(&handle,"fact-extraction",32,NOW).unwrap().is_empty(),"{revision}");
        }
    }
    // The legacy key for the same content is current too.
    let (kit,handle,_,sources)=fixture();
    let legacy=FactDerivationAdapter::work_key(&uuid::Uuid::from_bytes(handle.estate_uuid).to_string(),&sources[0]);
    assert!(kit.provider_upgrade_source_is_current(&handle,&legacy).unwrap());
}

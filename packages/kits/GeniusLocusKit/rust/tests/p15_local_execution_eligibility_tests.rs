// codechi:test rit
use std::{collections::{BTreeMap,BTreeSet},sync::Arc};
use genius_locus_kit::{EstateCoordinator,EstateHandle,preferred_worker::*,preferred_worker_control::*,derivations::DerivationStore};
use genius_locus_kit::lattice_suggestion_adapter::LatticeScorePolicy;
use locus_kit::{drawer_store::DrawerStore,drawer_store_inmemory::InMemoryDrawerStore,drawer_operational::CaptureChannel,
    estate_types::{OwnerCredentials,LatticeAnchor},frames::CaptureFrame};
use lattice_lib::lattice_scoring::{LatticeLabel,LatticeLabelCatalog,LatticeScore,LatticeScoreKind,LatticeScoreRequest,LatticeScoreResult,LatticeScorer};
const NOW:i64=1_700_000_000_000;
fn fixture()->(EstateCoordinator,EstateHandle) {
    let store=Arc::new(InMemoryDrawerStore::new(NOW,None).unwrap());let mut kit=EstateCoordinator::new();
    let handle=kit.open(store.clone() as Arc<dyn DrawerStore>,OwnerCredentials::new("p15-filing"),0,100).unwrap();
    let storage=DrawerStore::storage(store.as_ref()).unwrap();
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&PreferredWorkerStore::schema_declaration()).unwrap();
    (kit,handle)
}
fn catalog() -> LatticeLabelCatalog {
    LatticeLabelCatalog::new("p10-test-fdc-catalog", &"a".repeat(64), "en", 1, vec![
        LatticeLabel::new("500", "fdc:500", "Science", vec!["000".into(), "500".into()]),
        LatticeLabel::new("600", "fdc:600", "Technology", vec!["000".into(), "600".into()]),
    ])
}
fn policy() -> LatticeScorePolicy { LatticeScorePolicy { catalog_id: catalog().catalog_id,
    policy_revision: "filing-v1".into(), quality_ranks: BTreeMap::from([("qualified-filing-en-v1".into(),1)]),
    minimum_score_by_profile: BTreeMap::from([("qualified-filing-en-v1".into(),0.85)]) } }
struct ScriptedScorer(std::sync::atomic::AtomicUsize);
impl ScriptedScorer { fn new()->Self {Self(std::sync::atomic::AtomicUsize::new(0))} fn calls(&self)->usize {self.0.load(std::sync::atomic::Ordering::SeqCst)} }
impl LatticeScorer for ScriptedScorer {
    fn package_id(&self)->&str {"shared-classifier-package"}
    fn provider_recipe_id(&self)->&str {"filing-recipe-v1"}
    fn policy_profile_id(&self)->&str {"qualified-filing-en-v1"}
    fn supported_languages(&self)->BTreeSet<String> {BTreeSet::from(["en".into()])}
    fn label_limit(&self)->usize {14}
    fn input_limit(&self)->usize {4096}
    fn score(&self,request:&LatticeScoreRequest)->Result<LatticeScoreResult,String> {
        self.0.fetch_add(1,std::sync::atomic::Ordering::SeqCst);
        Ok(LatticeScoreResult::validate(request,self.package_id(),self.provider_recipe_id(),
            self.policy_profile_id(),vec![
                LatticeScore::new("600",0.91,LatticeScoreKind::Sigmoid),
                LatticeScore::new("500",0.12,LatticeScoreKind::Sigmoid)],
            request.catalog.labels.iter().map(|label|label.label_id.clone()).collect(),false))
    }
}
fn capture(kit:&mut EstateCoordinator,handle:&EstateHandle,text:&str) {
    // Admission and the scripted workers consume source rows, not SSC facts.
    kit.estate_for(handle).unwrap().capture(CaptureFrame::new(text,CaptureChannel::Typed,"p15-filing",LatticeAnchor::udc("500"),"test","test-v1"),NOW).unwrap();
}
fn configure(kit:&mut EstateCoordinator,handle:&EstateHandle,device:&str) {
    let scorer=ScriptedScorer::new();
    kit.configure_preferred_worker(handle,PreferredWorkerConfiguration {local_device_id:device.into(),language:"en".into(),
        authorized_scope_ref:"scope".into(),resource_class:if device=="phone" {WorkerResourceClass::Mobile}else{WorkerResourceClass::Desktop},
        policy:CoordinationPolicy::default(),catalog:vec![QualifiedWorkerProfile {task_id:"lattice-score".into(),language:"en".into(),
            shape_ids:["fdc.filing".into()].into(),package_id:scorer.package_id().into(),provider_recipe_id:scorer.provider_recipe_id().into(),
            contract_version:1,quality_profile_id:scorer.policy_profile_id().into(),rank:1}]}).unwrap();
}

use genius_locus_kit::local_execution_eligibility::*;
use fact_extraction_kit::*;
use std::sync::{Mutex,atomic::{AtomicUsize,Ordering}};
struct Extractor {calls:AtomicUsize,spec:FactExtractorModelSpec}
impl FactExtractor for Extractor {
    fn spec(&self)->&FactExtractorModelSpec {&self.spec}
    fn extract(&self,request:&FactExtractionRequest)->Result<FactExtractionResponse,FactExtractionError> {
        self.calls.fetch_add(1,Ordering::SeqCst);
        Ok(FactExtractionResponse {source_digest:request.source_digest.clone(),provider_id:self.spec.provider_id.clone(),
            model_id:self.spec.model_id.clone(),model_version:self.spec.model_version.clone(),schema_version:self.spec.schema_version.clone(),candidates:vec![]})
    }
}
fn mobile(thermal:LocalThermalState,power:LocalPowerState,lifecycle:LocalLifecycleState)->LocalExecutionInput {
    LocalExecutionInput {resource_class:WorkerResourceClass::Mobile,thermal,power,lifecycle,low_power_mode:false}
}
fn live(kit:&mut EstateCoordinator,handle:&EstateHandle,input:LocalExecutionInput)->Arc<Mutex<LocalExecutionInput>> {
    let cell=Arc::new(Mutex::new(input));let captured=cell.clone();
    kit.set_local_execution_input_provider(handle,Some(Arc::new(move||*captured.lock().unwrap()))).unwrap();cell
}
#[test]
fn fixed_inputs_never_infer_power_or_foreground_permission() {
    use LocalThermalState::*;use LocalPowerState::*;use LocalLifecycleState::*;
    let good=mobile(Nominal,External,Foreground);let mut low=good;low.low_power_mode=true;
    let cases=[
        (Some(good),LocalExecutionRequest::BackgroundBatch,DeviceExecutionMode::Auto,"localResourcesAvailable",32),
        (Some(mobile(Fair,External,Foreground)),LocalExecutionRequest::BackgroundBatch,DeviceExecutionMode::Auto,"localResourcesAvailable",32),
        (Some(mobile(Serious,External,Foreground)),LocalExecutionRequest::BackgroundBatch,DeviceExecutionMode::Local,"thermalPressure",0),
        (Some(mobile(Critical,External,Foreground)),LocalExecutionRequest::ForegroundSingleSource,DeviceExecutionMode::Local,"thermalPressure",0),
        (Some(mobile(LocalThermalState::Unknown,External,Foreground)),LocalExecutionRequest::BackgroundBatch,DeviceExecutionMode::Auto,"thermalUnknown",0),
        (Some(mobile(Nominal,LocalPowerState::Unknown,Foreground)),LocalExecutionRequest::ForegroundSingleSource,DeviceExecutionMode::Local,"powerUnknown",0),
        (Some(mobile(Nominal,Battery,Foreground)),LocalExecutionRequest::BackgroundBatch,DeviceExecutionMode::Local,"externalPowerRequired",0),
        (Some(mobile(Nominal,Battery,Foreground)),LocalExecutionRequest::ForegroundSingleSource,DeviceExecutionMode::Local,"explicitForegroundLocal",1),
        (Some(mobile(Nominal,External,Background)),LocalExecutionRequest::BackgroundBatch,DeviceExecutionMode::Auto,"mobileAppInactive",0),
        (Some(mobile(Nominal,External,Inactive)),LocalExecutionRequest::ForegroundSingleSource,DeviceExecutionMode::Local,"foregroundRequired",0),
        (Some(low),LocalExecutionRequest::BackgroundBatch,DeviceExecutionMode::Auto,"lowPowerMode",0),
        (Some(good),LocalExecutionRequest::ForegroundSingleSource,DeviceExecutionMode::DeferToPartner,"explicitLocalPreferenceRequired",0),
        (None,LocalExecutionRequest::ForegroundSingleSource,DeviceExecutionMode::Local,"lifecycleUnknown",0),
        (None,LocalExecutionRequest::BackgroundBatch,DeviceExecutionMode::Auto,"legacyHostAdmission",32),
    ];
    for (input,request,mode,reason,count) in cases {let r=local_execution_admission(input,request,mode);assert_eq!((r.reason,r.maximum_sources),(reason,count));assert_eq!(r.runnable(),count>0);}
}
#[test]
fn fact_duty_waits_without_catalog_and_bounds_explicit_single_source() {
    let (mut kit,handle)=fixture();
    // Fact publication uses the source-owned binding schema in addition to the FDC fixture.
    let storage=kit.inventory_snapshot_storage(&handle).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    capture(&mut kit,&handle,"Jack likes tea.");capture(&mut kit,&handle,"Jill likes coffee.");
    let extractor=Arc::new(Extractor {calls:AtomicUsize::new(0),spec:FactExtractorModelSpec {provider_id:"fixture".into(),model_id:"fixture".into(),model_version:"1".into(),schema_version:"kgfact-extraction-v1".into(),extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:16000,maximum_facts_per_source:8}});
    kit.activate_fact_extractor(extractor.clone() as Arc<dyn FactExtractor>,"recipe",&handle).unwrap();
    kit.permit_fact_extraction_for_testing(&handle,NOW).unwrap();
    let inputs=live(&mut kit,&handle,mobile(LocalThermalState::Critical,LocalPowerState::External,LocalLifecycleState::Foreground));
    kit.run_fact_extraction_batch(&handle,16,NOW).unwrap();let held=kit.fact_extraction_work_status(&handle,NOW).unwrap();
    assert_eq!((held.waiting_resource,held.runnable),(2,0));assert!(held.detail().contains("thermalPressure"));assert_eq!(extractor.calls.load(Ordering::SeqCst),0);
    // The installed provider's recipe is the workflow recipe activation recorded.
    let recipe=locus_kit::fact_extractor_model_store::FactExtractorModelStore::new(storage.clone()).active().unwrap().unwrap().recipe_id;
    let profile=QualifiedWorkerProfile {task_id:"fact-extraction".into(),language:"en".into(),shape_ids:["legacy.extract_all".into()].into(),package_id:"fixture@1".into(),provider_recipe_id:recipe,contract_version:1,quality_profile_id:"small".into(),rank:1};
    let mut unsupported=profile.clone();unsupported.package_id="uninstalled-large".into();unsupported.quality_profile_id="large".into();unsupported.rank=2;
    kit.configure_preferred_worker(&handle,PreferredWorkerConfiguration {local_device_id:"phone".into(),language:"en".into(),authorized_scope_ref:"scope".into(),catalog:vec![profile.clone(),unsupported],resource_class:WorkerResourceClass::Mobile,policy:CoordinationPolicy::default()}).unwrap();
    assert_eq!(kit.local_worker_choices(&handle,"fact-extraction").unwrap(),vec![profile]);
    let mut pref=DeviceExecutionPreference::automatic("phone","fact-extraction",WorkerResourceClass::Mobile);pref.mode=DeviceExecutionMode::Local;kit.set_device_execution_preference(&handle,&pref, 0).unwrap();
    *inputs.lock().unwrap()=mobile(LocalThermalState::Nominal,LocalPowerState::Battery,LocalLifecycleState::Foreground);
    kit.run_fact_extraction_batch(&handle,16,NOW).unwrap();assert_eq!(extractor.calls.load(Ordering::SeqCst),0);
    assert_eq!(kit.run_fact_extraction_batch_with_execution(&handle,16,NOW,LocalExecutionRequest::ForegroundSingleSource).unwrap().completed_sources,1);
    kit.set_fact_extraction_enabled(&handle,false,0).unwrap();
    kit.run_fact_extraction_batch_with_execution(&handle,16,NOW,LocalExecutionRequest::ForegroundSingleSource).unwrap();assert_eq!(extractor.calls.load(Ordering::SeqCst),1);
    kit.set_fact_extraction_enabled(&handle,true,0).unwrap();pref.mode=DeviceExecutionMode::DeferToPartner;pref.fallback=WorkerFallback::RemainDeferred;kit.set_device_execution_preference(&handle,&pref, 0).unwrap();
    kit.run_fact_extraction_batch_with_execution(&handle,16,NOW,LocalExecutionRequest::ForegroundSingleSource).unwrap();assert_eq!(extractor.calls.load(Ordering::SeqCst),1);
    pref.mode=DeviceExecutionMode::Local;kit.set_device_execution_preference(&handle,&pref, 0).unwrap();
    assert_eq!(kit.run_fact_extraction_batch_with_execution(&handle,16,NOW,LocalExecutionRequest::ForegroundSingleSource).unwrap().completed_sources,1);assert_eq!(extractor.calls.load(Ordering::SeqCst),2);
}
#[test]
fn filing_duty_uses_live_lifecycle_and_bounds_foreground_requests() {
    let (mut kit,handle)=fixture();capture(&mut kit,&handle,"A circuit analysis note.");capture(&mut kit,&handle,"Another circuit analysis note.");configure(&mut kit,&handle,"phone");
    let scorer=Arc::new(ScriptedScorer::new());
    kit.activate_lattice_scorer(&handle,genius_locus_kit::lattice_scoring::LatticeScorerActivation {scorer:scorer.clone(),catalog:catalog(),policy:policy()}).unwrap();
    assert_eq!(kit.local_worker_choices(&handle,"lattice-score").unwrap().len(),1);
    let inputs=live(&mut kit,&handle,mobile(LocalThermalState::Nominal,LocalPowerState::Battery,LocalLifecycleState::Foreground));
    let mut pref=DeviceExecutionPreference::automatic("phone","lattice-score",WorkerResourceClass::Mobile);pref.mode=DeviceExecutionMode::Local;kit.set_device_execution_preference(&handle,&pref, 0).unwrap();
    let held=kit.run_lattice_score_batch(&handle,scorer.as_ref(),&catalog(),&policy(),32,NOW).unwrap();assert_eq!((held.waiting_resource,held.scored),(2,0));assert_eq!(held.waiting_resource_reason.as_deref(),Some("externalPowerRequired"));assert_eq!(scorer.calls(),0);
    assert_eq!(kit.run_lattice_score_batch_with_execution(&handle,scorer.as_ref(),&catalog(),&policy(),32,NOW,LocalExecutionRequest::ForegroundSingleSource).unwrap().scored,1);
    *inputs.lock().unwrap()=mobile(LocalThermalState::Nominal,LocalPowerState::External,LocalLifecycleState::Background);
    let held=kit.run_lattice_score_batch(&handle,scorer.as_ref(),&catalog(),&policy(),32,NOW).unwrap();assert_eq!((held.waiting_resource,held.scored),(1,0));assert_eq!(scorer.calls(),1);
    *inputs.lock().unwrap()=mobile(LocalThermalState::Nominal,LocalPowerState::External,LocalLifecycleState::Foreground);
    assert_eq!(kit.run_lattice_score_batch(&handle,scorer.as_ref(),&catalog(),&policy(),32,NOW).unwrap().scored,1);assert_eq!(scorer.calls(),2);
}
#[test]
fn close_drops_application_telemetry_provider() {
    let (mut kit,handle)=fixture();let inputs=live(&mut kit,&handle,mobile(LocalThermalState::Nominal,LocalPowerState::External,LocalLifecycleState::Foreground));
    assert_eq!(Arc::strong_count(&inputs),2);kit.close(&handle).unwrap();assert_eq!(Arc::strong_count(&inputs),1);
}

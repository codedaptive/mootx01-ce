// codechi:test rit
use std::sync::{Arc,atomic::{AtomicUsize,Ordering}};
use fact_extraction_kit::*;
use genius_locus_kit::{EstateCoordinator,preferred_worker::*,preferred_worker_control::*,derivations::DerivationStore};
use locus_kit::{drawer_operational::CaptureChannel,drawer_store::DrawerStore,drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::{LatticeAnchor,OwnerCredentials},frames::CaptureFrame};
use queuekit::HLC;
const NOW:i64=1_700_000_000_000;
fn profile(quality:&str,rank:i64)->QualifiedWorkerProfile {QualifiedWorkerProfile {
    task_id:"fact-extraction".into(),language:"en".into(),shape_ids:["legacy.extract_all".into()].into(),
    package_id:quality.into(),provider_recipe_id:"recipe".into(),contract_version:1,quality_profile_id:quality.into(),rank}}
fn registration(device:&str,quality:&str,resource:WorkerResourceClass)->ProviderRegistration {ProviderRegistration {
    id:if device=="phone" {"00000000-0000-4000-8000-000000000001"}else{"00000000-0000-4000-8000-000000000002"}.into(),
    device_id:device.into(),task_id:"fact-extraction".into(),package_id:quality.into(),provider_recipe_id:"recipe".into(),
    contract_version:1,quality_profile_id:quality.into(),language_set:vec!["en".into()],shape_ids:vec!["legacy.extract_all".into()],
    authorized_scope_ref:"scope".into(),resource_class:resource,readiness:WorkerReadiness::LazyReady,
    issued_at:NOW,expires_at:NOW+86_400_000,record_revision:HLC {physical_time:NOW,logical_count:0,node_id:0}}}
struct Extractor {calls:AtomicUsize,spec:FactExtractorModelSpec}
impl FactExtractor for Extractor {
    fn spec(&self)->&FactExtractorModelSpec {&self.spec}
    fn extract(&self,request:&FactExtractionRequest)->Result<FactExtractionResponse,FactExtractionError> {
        self.calls.fetch_add(1,Ordering::SeqCst);
        Ok(FactExtractionResponse {source_digest:request.source_digest.clone(),provider_id:self.spec.provider_id.clone(),
            model_id:self.spec.model_id.clone(),model_version:self.spec.model_version.clone(),schema_version:self.spec.schema_version.clone(),candidates:vec![]})
    }
}
#[test]
fn feature_disable_without_worker_configuration_suppresses_actual_extractor() {
    let mut kit=EstateCoordinator::new();
    let store=Arc::new(InMemoryDrawerStore::new(NOW,None).unwrap());
    let handle=kit.open(store.clone() as Arc<dyn DrawerStore>,OwnerCredentials::new("p15"),0,100).unwrap();
    let storage=DrawerStore::storage(store.as_ref()).unwrap();
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&PreferredWorkerStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    kit.capture(&handle,CaptureFrame::new("Jack likes tea.",CaptureChannel::Typed,"facts",LatticeAnchor::udc("000"),"test","test-v1"),NOW).unwrap();
    let extractor=Arc::new(Extractor {calls:AtomicUsize::new(0),spec:FactExtractorModelSpec {
        provider_id:"fixture".into(),model_id:"fixture".into(),model_version:"1".into(),schema_version:"kgfact-extraction-v1".into(),
        extractor_kind:FactExtractorKind::SpecializedModel,maximum_input_characters:16000,maximum_facts_per_source:8}});
    kit.activate_fact_extractor(extractor.clone() as Arc<dyn FactExtractor>,"recipe",&handle).unwrap();
    kit.permit_fact_extraction_for_testing(&handle,NOW).unwrap();
    kit.set_fact_extraction_enabled(&handle,false,0).unwrap();
    kit.run_fact_extraction_batch(&handle,16,NOW).unwrap();
    assert_eq!(extractor.calls.load(Ordering::SeqCst),0);
    let held=kit.fact_extraction_work_status(&handle,NOW).unwrap();
    assert_eq!((held.runnable,held.disabled),(0,1));
    kit.set_fact_extraction_enabled(&handle,true,0).unwrap();
    assert_eq!(kit.run_fact_extraction_batch(&handle,16,NOW).unwrap().completed_sources,1);
    assert_eq!(extractor.calls.load(Ordering::SeqCst),1);
}
#[test]
fn qualification_scope_expiry_override_and_mobile_only() {
    use genius_locus_kit::derivations::{WorkKey,SourceRevision};
    let work=WorkKey {source_revision:SourceRevision {estate_id:"estate".into(),source_id:"source".into(),content_digest:"a".repeat(64),context_revision:"1".into()},
        task_id:"fact-extraction".into(),semantic_recipe_id:"recipe".into(),catalog_id:"catalog".into(),target_policy_revision:"1".into()};
    let phone=registration("phone","small",WorkerResourceClass::Mobile);let desk=registration("desktop","large",WorkerResourceClass::Desktop);
    let catalog=vec![profile("small",1),profile("large",2)];
    let shapes=["legacy.extract_all".into()].into();
    let mut device=DeviceExecutionPreference::automatic("phone","fact-extraction",WorkerResourceClass::Mobile);device.remote_wait_millis=100;
    let select=|device:&DeviceExecutionPreference,regs:&[ProviderRegistration],lang:&str,now|preferred_producer(&work,lang,&shapes,"scope","phone",&FeaturePreference::enabled("fact-extraction"),device,regs,&[],&catalog,NOW,now,&CoordinationPolicy::default());
    assert_eq!(select(&device,&[phone.clone(),desk.clone()],"en",NOW).execution,WorkerExecution::Deferred);
    assert_eq!(select(&device,&[phone.clone(),desk.clone()],"en",NOW+100).execution,WorkerExecution::Local);
    assert_eq!(select(&device,std::slice::from_ref(&phone),"en",NOW).execution,WorkerExecution::Local);
    assert_eq!(select(&device,&[phone.clone(),desk.clone()],"fr",NOW).execution,WorkerExecution::Unavailable);
    device.mode=DeviceExecutionMode::Local;
    assert_eq!(select(&device,&[phone,desk],"en",NOW).execution,WorkerExecution::Local);
}

#[test]
fn heartbeat_renews_stable_claim_and_takeover_waits_for_expiry() {
    use genius_locus_kit::derivations::{WorkKey,SourceRevision};
    let store=InMemoryDrawerStore::new(NOW,None).unwrap();
    let storage=DrawerStore::storage(&store).unwrap();
    storage.open(&PreferredWorkerStore::schema_declaration()).unwrap();
    let claims=PreferredWorkerStore::new(storage);
    let work=WorkKey {source_revision:SourceRevision {estate_id:"estate".into(),source_id:"source".into(),content_digest:"a".repeat(64),context_revision:"1".into()},
        task_id:"fact-extraction".into(),semantic_recipe_id:"recipe".into(),catalog_id:"catalog".into(),target_policy_revision:"1".into()};
    let policy=CoordinationPolicy {claim_duration_millis:60,renew_before_expiry_millis:20,..Default::default()};
    let local=PreferredWorkerDecision {execution:WorkerExecution::Local,selected_device_id:Some("phone".into()),registration_id:Some("local".into()),reason:"test",reconsider_at:None};
    let first=claims.claim(&work,&local,"phone",NOW,&policy).unwrap().unwrap();
    assert_eq!(claims.claim(&work,&local,"phone",NOW+10,&policy).unwrap().unwrap(),first);
    let renewed=claims.claim(&work,&local,"phone",NOW+41,&policy).unwrap().unwrap();
    assert_eq!(renewed.id,first.id);assert_eq!(renewed.issued_at,first.issued_at);assert_eq!(renewed.expires_at,NOW+101);assert_eq!(renewed.source_id,"source");
    let remote=PreferredWorkerDecision {selected_device_id:Some("desktop".into()),registration_id:Some("remote".into()),..local};
    assert!(claims.claim(&work,&remote,"desktop",NOW+100,&policy).unwrap().is_none());
    assert!(claims.claim(&work,&remote,"desktop",NOW+102,&policy).unwrap().is_some());
}

#[test]
fn configuration_and_public_preference_round_trip() {
    // The configuration directory goes when the test ends, pass or panic.
    let directory=crate::scratch::ScratchDir::new("p15-config");
    let config=PreferredWorkerConfiguration {local_device_id:"phone".into(),language:"en".into(),authorized_scope_ref:"scope".into(),
        catalog:vec![profile("small",1)],resource_class:WorkerResourceClass::Mobile,policy:CoordinationPolicy {registration_max_age_millis:2*86_400_000,..Default::default()}};
    std::fs::write(directory.join("qualified-workers.json"),serde_json::to_vec(&config).unwrap()).unwrap();
    let loaded=load_preferred_worker_configuration(&directory).unwrap().unwrap();
    assert_eq!(loaded.local_device_id,"phone");assert_eq!(loaded.catalog,config.catalog);
    let mut kit=EstateCoordinator::new();let store=Arc::new(InMemoryDrawerStore::new(NOW,None).unwrap());
    let storage=DrawerStore::storage(store.as_ref()).unwrap();
    storage.open(&PreferredWorkerStore::schema_declaration()).unwrap();
    let handle=kit.open(store.clone() as Arc<dyn DrawerStore>,OwnerCredentials::new("p15-settings"),0,100).unwrap();
    kit.configure_preferred_worker(&handle,loaded).unwrap();
    let mut longer_lived=registration("phone","small",WorkerResourceClass::Mobile);
    longer_lived.expires_at=NOW+2*86_400_000;
    kit.register_provider(&handle,&longer_lived,NOW).unwrap();
    assert_eq!(PreferredWorkerStore::new(storage).registrations("fact-extraction").unwrap()[0].expires_at,NOW+2*86_400_000);
    let raw=r#"{"deviceId":"phone","taskId":"fact-extraction","mode":"defer","localBudget":"mobile","remoteWaitMillis":100,"fallback":"remainDeferred"}"#;
    let key="device_execution.phone.fact-extraction";
    kit.set_worker_preference_json(&handle,key,raw, 0).unwrap();
    let value:DeviceExecutionPreference=serde_json::from_str(&kit.worker_preference_json(&handle,key).unwrap().unwrap()).unwrap();
    assert_eq!(value.mode,DeviceExecutionMode::DeferToPartner);assert_eq!(value.remote_wait_millis,100);
    assert!(kit.set_worker_preference_json(&handle,"device_execution.desktop.fact-extraction",raw, 0).is_err());
    kit.clear_preferred_worker_configuration(&handle);
    let stored=kit.worker_preference_json(&handle,key).unwrap().unwrap();
    let listed=kit.worker_preferences(&handle).unwrap();
    assert_eq!(listed.get(key),Some(&stored));
    // Neither feature row is stored here, so both list as their absent
    // defaults: keys sorted at every level, no `desiredQualityProfile` key,
    // the bytes Swift's sorted-key encoder writes.
    assert_eq!(listed.get("feature_preference.fact-extraction").map(String::as_str),
        Some(r#"{"enabled":false,"taskId":"fact-extraction","upgradePolicy":{"maximumSourcesPerBatch":1,"mode":"disabled","workKeys":[]}}"#));
    assert_eq!(listed.get("feature_preference.lattice-score").map(String::as_str),
        Some(r#"{"enabled":true,"taskId":"lattice-score","upgradePolicy":{"maximumSourcesPerBatch":1,"mode":"disabled","workKeys":[]}}"#));
    kit.close(&handle).unwrap();
    let reopened=kit.open(store as Arc<dyn DrawerStore>,OwnerCredentials::new("p15-settings"),0,100).unwrap();
    assert_eq!(kit.worker_preferences(&reopened).unwrap().get(key),Some(&stored));
}

#[test]
fn swift_hlc_json_fixture_roundtrips_payloads_and_stored_revision() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("../../Tests/Fixtures/adr032033/P15-worker-hlc.json")).unwrap();
    let registration:ProviderRegistration=serde_json::from_value(fixture["registration"].clone()).unwrap();
    let claim:WorkClaim=serde_json::from_value(fixture["claim"].clone()).unwrap();
    assert_eq!(registration.record_revision,HLC {physical_time:NOW,logical_count:7,node_id:-42});
    assert_eq!(claim.record_revision,registration.record_revision);
    assert_eq!(serde_json::to_value(&registration).unwrap(),fixture["registration"]);
    assert_eq!(serde_json::to_value(&claim).unwrap(),fixture["claim"]);
    let drawer_store=InMemoryDrawerStore::new(NOW,None).unwrap();
    let storage=DrawerStore::storage(&drawer_store).unwrap();
    storage.open(&PreferredWorkerStore::schema_declaration()).unwrap();
    let workers=PreferredWorkerStore::new(storage.clone());
    workers.register(&registration,NOW,&CoordinationPolicy::default()).unwrap();
    let decoded=workers.registrations("fact-extraction").unwrap();
    assert_eq!(decoded,vec![registration]);
    let rows=storage.row_store().query("model_provider_registrations",None,&[],Some(1),None).unwrap();
    let Some(persistence_kit::TypedValue::Blob(bytes))=rows[0].get("record_revision") else {panic!("missing HLC payload")};
    let stored:serde_json::Value=serde_json::from_slice(bytes).unwrap();
    assert_eq!(stored,fixture["registration"]["recordRevision"]);
    assert!(stored.get("nodeId").is_none(),"HLC uses established uppercase nodeID");
}

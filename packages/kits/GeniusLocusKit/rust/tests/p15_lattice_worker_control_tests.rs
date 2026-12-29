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
    kit.capture(handle,CaptureFrame::new(text,CaptureChannel::Typed,"p15-filing",LatticeAnchor::udc("500"),"test","test-v1"),NOW).unwrap();
}
fn configure(kit:&mut EstateCoordinator,handle:&EstateHandle,device:&str) {
    let scorer=ScriptedScorer::new();
    kit.configure_preferred_worker(handle,PreferredWorkerConfiguration {local_device_id:device.into(),language:"en".into(),
        authorized_scope_ref:"scope".into(),resource_class:if device=="phone" {WorkerResourceClass::Mobile}else{WorkerResourceClass::Desktop},
        policy:CoordinationPolicy::default(),catalog:vec![QualifiedWorkerProfile {task_id:"lattice-score".into(),language:"en".into(),
            shape_ids:["fdc.filing".into()].into(),package_id:scorer.package_id().into(),provider_recipe_id:scorer.provider_recipe_id().into(),
            contract_version:1,quality_profile_id:scorer.policy_profile_id().into(),rank:1}]}).unwrap();
}
fn advertise_desktop(kit:&EstateCoordinator,handle:&EstateHandle) {
    let scorer=ScriptedScorer::new();
    kit.register_provider(handle,&ProviderRegistration {id:"00000000-0000-4000-8000-000000000002".into(),device_id:"desktop".into(),
        task_id:"lattice-score".into(),package_id:scorer.package_id().into(),provider_recipe_id:scorer.provider_recipe_id().into(),
        contract_version:1,quality_profile_id:scorer.policy_profile_id().into(),language_set:vec!["en".into()],shape_ids:vec!["fdc.filing".into()],
        authorized_scope_ref:"scope".into(),resource_class:WorkerResourceClass::Desktop,readiness:WorkerReadiness::LazyReady,
        issued_at:NOW,expires_at:NOW+86_400_000,record_revision:queuekit::HLC {physical_time:NOW,logical_count:0,node_id:0}},NOW).unwrap();
}
#[test]
fn disable_without_catalog_prevents_scorer_invocation() {
    let (mut kit,handle)=fixture();capture(&mut kit,&handle,"A circuit analysis note.");let scorer=ScriptedScorer::new();
    let mut feature=FeaturePreference::enabled("lattice-score");feature.enabled=false;kit.set_feature_preference(&handle,&feature, 0).unwrap();
    kit.run_lattice_score_batch(&handle,&scorer,&catalog(),&policy(),32,NOW).unwrap();assert_eq!(scorer.calls(),0);
    feature.enabled=true;kit.set_feature_preference(&handle,&feature, 0).unwrap();
    assert_eq!(kit.run_lattice_score_batch(&handle,&scorer,&catalog(),&policy(),32,NOW).unwrap().scored,1);
    assert_eq!(scorer.calls(),1);
}
#[test]
fn auto_defer_and_persisted_wait_fallback_control_phone_invocations() {
    let (mut kit,handle)=fixture();capture(&mut kit,&handle,"A circuit analysis note.");configure(&mut kit,&handle,"phone");advertise_desktop(&kit,&handle);
    let phone=ScriptedScorer::new();
    assert_eq!(kit.run_lattice_score_batch(&handle,&phone,&catalog(),&policy(),32,NOW).unwrap().deferred,1);
    let mut pref=DeviceExecutionPreference::automatic("phone","lattice-score",WorkerResourceClass::Mobile);
    pref.mode=DeviceExecutionMode::DeferToPartner;pref.remote_wait_millis=1000;pref.fallback=WorkerFallback::RemainDeferred;
    kit.set_device_execution_preference(&handle,&pref, 0).unwrap();
    assert_eq!(kit.run_lattice_score_batch(&handle,&phone,&catalog(),&policy(),32,NOW+2000).unwrap().deferred,1);assert_eq!(phone.calls(),0);
    pref.fallback=WorkerFallback::LocalAfterWait;kit.set_device_execution_preference(&handle,&pref, 0).unwrap();
    assert_eq!(kit.run_lattice_score_batch(&handle,&phone,&catalog(),&policy(),32,NOW+2000).unwrap().scored,1);
    kit.run_lattice_score_batch(&handle,&phone,&catalog(),&policy(),32,NOW+2000).unwrap();assert_eq!(phone.calls(),1);
}
#[test]
fn desktop_consumes_once_and_local_override_is_source_bound() {
    let (mut kit,handle)=fixture();capture(&mut kit,&handle,"A circuit analysis note.");configure(&mut kit,&handle,"phone");advertise_desktop(&kit,&handle);
    let phone=ScriptedScorer::new();let desktop=ScriptedScorer::new();
    kit.run_lattice_score_batch(&handle,&phone,&catalog(),&policy(),32,NOW).unwrap();configure(&mut kit,&handle,"desktop");
    assert_eq!(kit.run_lattice_score_batch(&handle,&desktop,&catalog(),&policy(),32,NOW).unwrap().scored,1);
    assert_eq!((phone.calls(),desktop.calls()),(0,1));
    configure(&mut kit,&handle,"phone");capture(&mut kit,&handle,"A second circuit note.");
    let mut pref=DeviceExecutionPreference::automatic("phone","lattice-score",WorkerResourceClass::Mobile);pref.mode=DeviceExecutionMode::Local;
    kit.set_device_execution_preference(&handle,&pref, 0).unwrap();
    assert_eq!(kit.run_lattice_score_batch(&handle,&phone,&catalog(),&policy(),32,NOW).unwrap().scored,1);
    kit.run_lattice_score_batch(&handle,&phone,&catalog(),&policy(),32,NOW).unwrap();assert_eq!((phone.calls(),desktop.calls()),(1,1));
}

/// "Bob’s Mac" with a right single quotation mark (U+2019): the device name the
/// non-ASCII envelope tests use. Envelope identifiers are ASCII when written.
/// Swift twin: `DerivationWriteTimeASCIITests`.
const NON_ASCII_DEVICE: &str = "Bob\u{2019}s Mac";

fn ascii_result(producer: &str, shape: &str) -> Result<genius_locus_kit::derivations::DerivationResult,
    genius_locus_kit::derivations::DerivationStoreError> {
    use genius_locus_kit::derivations::{DerivationCoverage, DerivationOutcome, DerivationResult, SourceRevision, WorkKey};
    DerivationResult::new(WorkKey::new(SourceRevision::new("estate", "source", "content", "content-kind:0"), "task", "recipe",
        "catalog", "policy"), producer, "model@1", "recipe", "profile", DerivationOutcome::CompleteEmpty,
        DerivationCoverage::new(vec![shape.into()], BTreeMap::new(), vec![], true, None), vec![], 0)
}

#[test]
fn non_ascii_producer_device_id_is_refused_at_construction() {
    use genius_locus_kit::derivations::DerivationStoreError;
    assert!(ascii_result("bobs-mac", "shape").is_ok());
    assert_eq!(ascii_result(NON_ASCII_DEVICE, "shape"),
        Err(DerivationStoreError::Invalid("non-ASCII identifier producerDeviceId".into())));
    // A decomposed accent is non-ASCII too, at any identifier field.
    assert_eq!(ascii_result("bobs-mac", "shape-e\u{0301}"),
        Err(DerivationStoreError::Invalid("non-ASCII identifier coverage.requestedShapeIds".into())));
}

#[test]
fn non_ascii_local_device_id_is_refused_when_set() {
    let (mut kit, handle) = fixture();
    let configuration = |device: &str| PreferredWorkerConfiguration { local_device_id: device.into(), language: "en".into(),
        authorized_scope_ref: "scope".into(), catalog: vec![], resource_class: WorkerResourceClass::Desktop,
        policy: CoordinationPolicy::default() };
    let error = kit.configure_preferred_worker(&handle, configuration(NON_ASCII_DEVICE)).unwrap_err();
    assert!(error.contains("invalid manifest field") && error.contains("localDeviceId"), "{error}");
    kit.configure_preferred_worker(&handle, configuration("bobs-mac")).unwrap();
}

/// A scorer with the given envelope ids, never run: activation refuses a
/// non-ASCII package id, recipe id or profile id, naming the setting. Swift twin:
/// `DerivationWriteTimeASCIITests.nonASCIIPackageIDsAreRefusedAtActivation` and
/// `nonASCIIRecipeAndProfileIDsAreRefusedAtActivation`.
struct IdScorer { package: &'static str, recipe: &'static str, profile: &'static str }
impl LatticeScorer for IdScorer {
    fn package_id(&self)->&str {self.package}
    fn provider_recipe_id(&self)->&str {self.recipe}
    fn policy_profile_id(&self)->&str {self.profile}
    fn supported_languages(&self)->BTreeSet<String> {BTreeSet::from(["en".into()])}
    fn label_limit(&self)->usize {14}
    fn input_limit(&self)->usize {4096}
    fn score(&self,_:&LatticeScoreRequest)->Result<LatticeScoreResult,String> {Err("never scored".into())}
}

#[test]
fn non_ascii_lattice_ids_are_refused_at_activation() {
    use genius_locus_kit::lattice_scoring::LatticeScorerActivation;
    let (mut kit, handle) = fixture();
    let ascii = IdScorer { package: "shared-classifier-package", recipe: "filing-recipe-v1", profile: "qualified-filing-en-v1" };
    for (scorer, setting) in [
        (IdScorer { package: "classifieur-\u{e9}", ..ascii }, "packageId"),
        (IdScorer { recipe: "recette-\u{e9}", ..ascii }, "providerRecipeId"),
        (IdScorer { profile: "profil-e\u{301}", ..ascii }, "policyProfileId"),
    ] {
        // The profile is qualified in the policy, so only the ASCII rule refuses it.
        let mut policy = policy();
        policy.quality_ranks.insert(scorer.profile.into(), 1);
        policy.minimum_score_by_profile.insert(scorer.profile.into(), 0.85);
        let error = kit.activate_lattice_scorer(&handle, LatticeScorerActivation { scorer: Arc::new(scorer),
            catalog: catalog(), policy }).unwrap_err();
        assert!(error.contains("invalid manifest field") && error.contains(setting), "{error}");
    }
    kit.activate_lattice_scorer(&handle, LatticeScorerActivation { scorer: Arc::new(ascii),
        catalog: catalog(), policy: policy() }).unwrap();
}

/// The filing policy's catalog id and revision become every filing work key's
/// `catalogId` and `targetPolicyRevision`, so a non-ASCII value is refused at
/// activation, naming the setting. Swift twin:
/// `DerivationWriteTimeASCIITests.nonASCIILatticePolicyIDsAreRefusedAtActivation`.
#[test]
fn non_ascii_lattice_policy_ids_are_refused_at_activation() {
    use genius_locus_kit::lattice_scoring::LatticeScorerActivation;
    let (mut kit, handle) = fixture();
    let scorer = || Arc::new(IdScorer { package: "shared-classifier-package", recipe: "filing-recipe-v1",
        profile: "qualified-filing-en-v1" });
    // The catalog carries the same id, so only the ASCII rule refuses it.
    let mut named = catalog();
    named.catalog_id = "catalogue-\u{e9}".into();
    let mut policy_named = policy();
    policy_named.catalog_id = named.catalog_id.clone();
    let error = kit.activate_lattice_scorer(&handle, LatticeScorerActivation { scorer: scorer(),
        catalog: named, policy: policy_named }).unwrap_err();
    assert!(error.contains("invalid manifest field") && error.contains("catalogId"), "{error}");
    let mut revised = policy();
    revised.policy_revision = "re\u{301}vision-v1".into();
    let error = kit.activate_lattice_scorer(&handle, LatticeScorerActivation { scorer: scorer(),
        catalog: catalog(), policy: revised }).unwrap_err();
    assert!(error.contains("invalid manifest field") && error.contains("policyRevision"), "{error}");
    kit.activate_lattice_scorer(&handle, LatticeScorerActivation { scorer: scorer(),
        catalog: catalog(), policy: policy() }).unwrap();
}

/// An accepted lattice result whose artifact
/// fails validation never settles its source. `stored_kind` / `stored_bytes`
/// stand in for what an earlier build accepted: an `fdc-score.v1` artifact
/// (serde_json's number form, `0.91` and `0.12` here, the kind alone refuses
/// it), or a malformed one under the current kind. The result is staged and
/// accepted as that build did (its own validator, here one that accepts) under
/// a profile that outranks the scorer's, so plain `commit` would retain it: the
/// source is owed, the worker scores it once more and the new result replaces
/// the old pointer through `commit_replacing_invalid`; after that the source is
/// settled. Swift twin: `P15LatticeWorkerControlTests.invalidAcceptedArtifactIsRescored`.
fn invalid_accepted_artifact_is_rescored(stored_kind: &str, stored_bytes: impl Fn(&LatticeScoreResult) -> Vec<u8>) {
    use genius_locus_kit::derivations::*;
    use genius_locus_kit::lattice_scoring::LatticeScorerActivation;
    use genius_locus_kit::lattice_suggestion_adapter::LatticeSuggestionAdapter as A;
    let store=Arc::new(InMemoryDrawerStore::new(NOW,None).unwrap());let mut kit=EstateCoordinator::new();
    let handle=kit.open(store.clone() as Arc<dyn DrawerStore>,OwnerCredentials::new("p15-filing"),0,100).unwrap();
    let storage=DrawerStore::storage(store.as_ref()).unwrap();
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&PreferredWorkerStore::schema_declaration()).unwrap();
    // The stored result's profile ranks 5, the scorer's 1.
    let policy=|| { let mut policy=policy(); policy.quality_ranks.insert("stored-filing-profile".into(),5); policy };
    let drawer=kit.capture(&handle,CaptureFrame::new("A circuit analysis note.",CaptureChannel::Typed,"p15-filing",
        LatticeAnchor::udc("500"),"test","test-v1"),NOW).unwrap();
    let estate_id=uuid::Uuid::from_bytes(handle.estate_uuid).to_string();
    let revision=A::source_revision(&estate_id,&drawer);
    let work=A::work_key(revision.clone(),&policy());
    let scorer=ScriptedScorer::new();
    let score=scorer.score(&LatticeScoreRequest::new(&revision.digest().unwrap(),&drawer.content,&drawer.udc_code,
        catalog(),2,2)).unwrap();
    let bytes=stored_bytes(&score);
    let reference=DerivationArtifactRef::new(A::ARTIFACT_ID,stored_kind,1,DerivationIdentity::raw_digest(&bytes),bytes.len() as i64,1);
    let coverage=DerivationCoverage::new(vec![A::SHAPE_ID.into()],BTreeMap::from([(A::SHAPE_ID.into(),
        vec![SourceByteRange::new(0,drawer.content.len() as i64)])]),vec![],true,None);
    let old=DerivationResult::new(work.clone(),"local",&score.package_id,&score.provider_recipe_id,"stored-filing-profile",
        DerivationOutcome::CompleteWithResults,coverage,vec![reference],NOW-1).unwrap();
    let derivations=DerivationStore::new(storage.clone());
    derivations.stage(&old).unwrap();
    derivations.stage_part(&DerivationResultPart::new(&old.result_id,A::ARTIFACT_ID,0,bytes)).unwrap();
    let snapshot=DerivationSourceSnapshot::new(revision.clone(),&drawer.content,true,true);
    let acceptance=DerivationAcceptancePolicy::new(A::TASK_ID,A::SEMANTIC_RECIPE_ID,&policy().catalog_id,
        &policy().policy_revision,policy().quality_ranks.clone());
    let prepared=derivations.prepare(&old.result_id,Some(&snapshot),&acceptance,Some(&|_,_,_|Ok(true))).unwrap().prepared.unwrap();
    storage.transaction(persistence_kit::IsolationLevel::Serializable,&mut |tx| {
        assert_eq!(DerivationStore::commit(&prepared,&snapshot,tx.row_store().as_ref()).unwrap(),DerivationDisposition::Accepted);
        Ok(())
    }).unwrap();
    assert_eq!(derivations.accepted(&work).unwrap().map(|r|r.result_id),Some(old.result_id.clone()));
    // Owed, not offered for review.
    kit.activate_lattice_scorer(&handle,LatticeScorerActivation {scorer:Arc::new(ScriptedScorer::new()),catalog:catalog(),policy:policy()}).unwrap();
    assert_eq!(kit.lattice_score_owed_count(&handle).unwrap(),1,"{stored_kind}");
    assert!(kit.review_lattice_scores(&handle,std::slice::from_ref(&drawer.id),&catalog(),&policy()).unwrap().is_empty());
    // Re-scored once, and the new result replaces the pointer.
    let report=kit.run_lattice_score_batch(&handle,&scorer,&catalog(),&policy(),32,NOW).unwrap();
    assert_eq!((report.scored,scorer.calls()),(1,2),"{stored_kind}");
    let accepted=derivations.accepted(&work).unwrap().unwrap();
    assert_ne!(accepted.result_id,old.result_id);
    assert_eq!(accepted.artifact_refs[0].kind,"fdc-score.v2");
    let suggestions=kit.review_lattice_scores(&handle,std::slice::from_ref(&drawer.id),&catalog(),&policy()).unwrap();
    assert_eq!(suggestions.iter().map(|s|s.result_id.as_str()).collect::<Vec<_>>(),[accepted.result_id.as_str()]);
    // Settled: not owed, not scored again.
    assert_eq!(kit.lattice_score_owed_count(&handle).unwrap(),0);
    kit.run_lattice_score_batch(&handle,&scorer,&catalog(),&policy(),32,NOW).unwrap();
    assert_eq!(scorer.calls(),2);
}

#[test]
// slow: invalid_accepted_artifact_is_rescored captures its source through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn an_accepted_v1_artifact_is_rescored() {
    invalid_accepted_artifact_is_rescored("fdc-score.v1",
        |score| genius_locus_kit::derivations::DerivationIdentity::canonical_data(score).unwrap());
}

#[test]
// slow: invalid_accepted_artifact_is_rescored captures its source through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn an_accepted_malformed_artifact_is_rescored() {
    invalid_accepted_artifact_is_rescored("fdc-score.v2", |_| b"{\"scores\":[]}".to_vec());
}

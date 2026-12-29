// codechi:test rit
// The duty's restart scopes and its deferral order around provider upgrades.

use std::sync::Arc;

use fact_extraction_kit::FactExtractionOutcome as Outcome;
use locus_kit::drawer::Drawer;

use super::{stamp, stream, work_id, Progress, RestartScope};
use crate::brain::fact_extraction_duty::source_digest;
use crate::coordinator::EstateCoordinator;
use std::sync::atomic::{AtomicUsize, Ordering};
use crate::preferred_worker::*;
use crate::preferred_worker_control::*;
use crate::derivations::{DerivationStore, FactDerivationAdapter};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::drawer_operational::CaptureChannel;

const NOW: i64 = 1_700_000_000_000;

/// Every restart keeps the lease; a same-work restart also keeps the
/// partial-pass bound, backoff, first-owed time and refusal count.
#[test]
fn restart_scopes_keep_what_they_should() {
    let drawer = Drawer::new("source", "Jack's birthday is June 20th.", "parent", "test", 0, "test-v1");
    let mut held = Progress::new(&drawer, "old".into(), "old", 1);
    held.lease_until = 99.0; held.lease_token = "other-worker".into(); held.partial_passes = 1; held.next_attempt_at = 50.0;
    held.coordination_first_owed_at = Some(7); held.source_change_refusals = Some(2); held.next_start = 5;
    let mut same = held.clone();
    same.restart(RestartScope::SameWork, &drawer, "new", "new", 9, true);
    assert_eq!((same.lease_until, same.lease_token.as_str()), (99.0, "other-worker"));
    assert_eq!((same.partial_passes, same.next_attempt_at, same.coordination_first_owed_at, same.source_change_refusals), (1, 50.0, Some(7), Some(2)));
    assert!(same.next_start == 0 && same.typed.is_some() && same.source_digest == "new" && same.recipe_id == "new");
    let mut new = held.clone();
    new.restart(RestartScope::NewWork, &drawer, "new", "new", 9, false);
    assert_eq!((new.lease_until, new.lease_token.as_str()), (99.0, "other-worker"), "every restart keeps the lease");
    assert_eq!((new.partial_passes, new.next_attempt_at, new.coordination_first_owed_at, new.source_change_refusals), (0, 0.0, None, None));
    assert!(new.next_start == 0 && new.typed.is_none());
}

struct Provider { calls: AtomicUsize, spec: fact_extraction_kit::FactExtractorModelSpec }
impl fact_extraction_kit::FactExtractor for Provider {
    fn spec(&self) -> &fact_extraction_kit::FactExtractorModelSpec { &self.spec }
    fn extract(&self, request: &fact_extraction_kit::FactExtractionRequest)
        -> Result<fact_extraction_kit::FactExtractionResponse, fact_extraction_kit::FactExtractionError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(fact_extraction_kit::FactExtractionResponse { source_digest: request.source_digest.clone(),
            provider_id: self.spec.provider_id.clone(), model_id: self.spec.model_id.clone(),
            model_version: self.spec.model_version.clone(), schema_version: self.spec.schema_version.clone(),
            candidates: vec![fact_extraction_kit::FactCandidate { source_attribution_proof: None,
                subject: if request.source_text.starts_with("Jill") { "Jill" } else { "Jack" }.into(),
                predicate: "likes".into(), object: "tea".into(), evidence_quote: request.source_text.clone(), confidence: 0.99,
                assertion_kind: fact_extraction_kit::FactAssertionKind::Asserted, search_aliases: vec![] }] })
    }
}
fn spec(model: &str) -> fact_extraction_kit::FactExtractorModelSpec {
    fact_extraction_kit::FactExtractorModelSpec { provider_id: "fixture".into(), model_id: model.into(), model_version: "1".into(),
        schema_version: "kgfact-extraction-v1".into(), extractor_kind: fact_extraction_kit::FactExtractorKind::SpecializedModel,
        maximum_input_characters: 16000, maximum_facts_per_source: 8 }
}
fn provider(model: &str) -> Arc<Provider> { Arc::new(Provider { calls: AtomicUsize::new(0), spec: spec(model) }) }
/// The workflow recipe activation records for `model`, read from a scratch estate.
fn recipe(model: &str) -> String {
    let mut kit = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = kit.open(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("recipe-probe"), 0, 100).unwrap();
    kit.activate_fact_extractor(provider(model), model, &handle).unwrap();
    locus_kit::fact_extractor_model_store::FactExtractorModelStore::new(DrawerStore::storage(store.as_ref()).unwrap())
        .active().unwrap().unwrap().recipe_id
}

/// The duty's deferral order: a source at
/// its partial-pass bound is deferred before the upgrade step, so a settled
/// upgrade checkpoint at the bound leaves its ticket pending rather than
/// finishing it rejected, and the new provider is not invoked.
#[test]
fn a_source_at_its_partial_pass_bound_defers_before_the_upgrade_step() {
    let mut kit = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = kit.open(store.clone() as Arc<dyn DrawerStore>, OwnerCredentials::new("upgrade-order"), 0, 100).unwrap();
    let storage = DrawerStore::storage(store.as_ref()).unwrap();
    crate::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&PreferredWorkerStore::schema_declaration()).unwrap();
    storage.open(&locus_kit::fact_derivation_binding::FactDerivationBindingStore::schema_declaration()).unwrap();
    kit.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
    let sources: Vec<Drawer> = ["Jack likes tea.", "Jill likes tea."].into_iter().map(|text| kit.capture(&handle, CaptureFrame::new(text,
        CaptureChannel::Typed, "facts", LatticeAnchor::udc("000"), "test", "test-v1"), NOW).unwrap()).collect();
    kit.activate_fact_extractor(provider("old"), "old", &handle).unwrap();
    kit.run_fact_extraction_batch(&handle, 32, NOW).unwrap();
    let work = FactDerivationAdapter::work_key(&uuid::Uuid::from_bytes(handle.estate_uuid).to_string(), &sources[0]);
    let catalog = vec![QualifiedWorkerProfile { task_id: "fact-extraction".into(), language: "en".into(), shape_ids: ["legacy.extract_all".into()].into(),
        package_id: "old@1".into(), provider_recipe_id: recipe("old"), contract_version: 1,
        quality_profile_id: FactDerivationAdapter::quality_profile_id(&spec("old")), rank: 1 },
        QualifiedWorkerProfile { task_id: "fact-extraction".into(), language: "en".into(), shape_ids: ["legacy.extract_all".into()].into(),
        package_id: "new@1".into(), provider_recipe_id: recipe("new"), contract_version: 1, quality_profile_id: "qualified-upgrade".into(), rank: 2 }];
    kit.configure_preferred_worker(&handle, PreferredWorkerConfiguration { local_device_id: "local".into(), language: "en".into(),
        authorized_scope_ref: "scope".into(), catalog, resource_class: WorkerResourceClass::Desktop, policy: CoordinationPolicy::default() }).unwrap();
    let mut feature = FeaturePreference::enabled("fact-extraction");
    feature.upgrade_policy = ProviderUpgradePolicy { mode: ProviderUpgradeMode::SelectedSources, work_keys: vec![work], maximum_sources_per_batch: 1 };
    kit.set_feature_preference(&handle, &feature, 0).unwrap();
    let new = provider("new");
    kit.activate_fact_extractor(new.clone(), "new", &handle).unwrap();
    let ticket = kit.prepare_provider_upgrade_batch(&handle, "fact-extraction", 32, NOW).unwrap().remove(0);
    // The upgrade's checkpoint: settled (rejected) and at the partial-pass bound.
    let recipe_id = locus_kit::fact_extractor_model_store::FactExtractorModelStore::new(storage.clone()).active().unwrap().unwrap().recipe_id;
    let mut state = Progress::new(&sources[0], source_digest(&sources[0].content), &recipe_id, spec("new").maximum_input_characters);
    state.outcome = Outcome::Rejected; state.partial_passes = 2;
    assert!(kit.fact_checkpoints(&handle).unwrap().compare_and_swap(&work_id(&format!("upgrade:{}", ticket.id)), &stream(), None,
        &serde_json::to_vec(&state).unwrap(), stamp(0)).unwrap());
    assert_eq!(kit.provider_upgrade_owed_count(&handle, "fact-extraction").unwrap(), 1);
    let report = kit.run_fact_extraction_batch(&handle, 32, NOW).unwrap();
    assert!(report.deferred_sources >= 1);
    assert_eq!(new.calls.load(Ordering::SeqCst), 0);
    assert_eq!(kit.provider_upgrade_owed_count(&handle, "fact-extraction").unwrap(), 1,
        "the partial-pass deferral comes first, so the upgrade ticket stays pending");
}

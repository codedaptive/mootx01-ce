// A paired producer and receiver after the producer filed, derived and
// accepted one source, with the receiver's acceptance policies.

use std::{collections::BTreeMap, sync::Arc};

use convergence_kit::{FederationRelay, HyperplaneFamilySpec, SyncEngine};
use fact_extraction_kit::{FactExtractor, FactQualificationMode, FactQualificationPolicy};
use genius_locus_kit::{
    derivation_receiver::{DerivationReceiverPolicies, LatticeReceiverProfile},
    derivations::{DerivationAcceptancePolicy, DerivationResult, DerivationStore}};
use locus_kit::{adjectives::AdjectiveSensitivity, drawer_operational::CaptureChannel,
    estate_types::LatticeAnchor, frames::CaptureFrame};
use persistence_kit::TypedValue;
use uuid::Uuid;

use super::birthday_extractor::BirthdayExtractor;
use super::peer::{peer, peer_manifest, Peer};
use super::scorers::{lattice_profile, FilingScorer, NegativeQualifier};
use super::shared_fixture::{fixture, NOW};
use super::transport::rows;

pub(crate) fn produced() -> (Peer, Peer, String, String, DerivationReceiverPolicies) {
    produced_kind("facts", None)
}
pub(crate) fn produced_kind(kind: &str, hook: Option<convergence_kit::types::IntegrityHookFn>)
    -> (Peer, Peer, String, String, DerivationReceiverPolicies) {
    let id = Uuid::parse_str(fixture()["estateID"].as_str().unwrap()).unwrap();
    let relay = Arc::new(FederationRelay::new());
    let mut a = peer(id, relay.clone());
    let mut b = peer(id, relay);
    if kind == "mixed" {
        let mut extractor = BirthdayExtractor::new();
        extractor.rejected_reasons = vec!["duplicate_model_candidate".into(), "duplicate_model_candidate".into(),
            "missing_required_verbatim_field".into()];
        a.extractor = Arc::new(extractor);
    }
    let f = fixture();
    let source_text = match kind { "lattice" => f["classifierText"].as_str().unwrap(),
        "negative" => "Hello there.", _ => f["sourceText"].as_str().unwrap() };
    let code = if kind == "lattice" { f["currentCode"].as_str().unwrap() } else { "004" };
    let mut frame = CaptureFrame::new(source_text, CaptureChannel::Typed,
        "p14-fixture", LatticeAnchor::udc(code), "p14-fixture", "p14-fixture-v1");
    frame.lineage_id = Some(Uuid::new_v4());
    frame.sensitivity = AdjectiveSensitivity::Normal;
    let source_id = a.coordinator.capture(&a.handle, frame, NOW).unwrap().id;
    if kind == "accepted" {
        // An accepted source needs trust of canonical, derived or proposed (LocusKit S-1); facts filed from it
        // copy its whole adjective bitmap, so they are filed accepted.
        use locus_kit::frames::MutationKind;
        a.coordinator.mutate_at(&a.handle, &source_id, MutationKind::CorrectTrust(locus_kit::adjectives::Trust::Canonical), None, NOW).unwrap();
        a.coordinator.mutate_at(&a.handle, &source_id, MutationKind::Accept, None, NOW).unwrap();
    }
    if kind == "lattice" {
        let (catalog, policy) = lattice_profile();
        assert_eq!(a.coordinator.run_lattice_score_batch(&a.handle, &FilingScorer,
            &catalog, &policy, 1, NOW).unwrap().scored, 1);
    } else {
        a.coordinator.activate_fact_extractor(a.extractor.clone() as Arc<dyn FactExtractor>,
            "p14-fixture-recipe", &a.handle).unwrap();
        if kind == "negative" {
            a.coordinator.activate_fact_qualifier(Arc::new(NegativeQualifier),
                FactQualificationPolicy { mode: FactQualificationMode::Filter,
                    profile_id: "p14-qualified-en-v1".into(), qualified_for_filtering: true,
                    languages: vec!["en".into()], positive_threshold: 0.8, negative_threshold: 0.2 },
                Some("en".into()), &a.handle).unwrap();
        }
        let completed = a.coordinator.run_fact_extraction_batch(&a.handle, 1, NOW).unwrap();
        assert_eq!(completed.facts_filed, if kind == "negative" { 0 } else { 1 });
    }
    let task = match kind { "lattice" => "lattice-score", "negative" => "fact-qualification", _ => "fact-extraction" };
    // The duty's attempt record for the publishing chunk sits beside the
    // published result; the transfer carries the result the duty accepted.
    let derivations = DerivationStore::new(a.storage.clone());
    let result = rows(&a, "derivation_results").iter().filter_map(|row| {
        match row.get("envelope") { Some(TypedValue::Blob(bytes)) =>
            Some(serde_json::from_slice::<DerivationResult>(bytes).unwrap()), _ => None }
    }).find(|result| result.work_key.task_id == task && result.work_key.source_revision.source_id == source_id
        && derivations.accepted(&result.work_key).unwrap().is_some_and(|accepted| accepted.result_id == result.result_id))
        .expect("the producer completed and accepted this task through its duty");
    let quality = result.quality_profile_id.clone();
    let result_id = result.result_id.clone();
    let work = result.work_key;
    let policy = DerivationAcceptancePolicy::new(work.task_id, work.semantic_recipe_id,
        work.catalog_id, work.target_policy_revision, BTreeMap::from([(quality, 1)]));
    // B intentionally has no activated extractor or model provider.
    let lattice = if kind == "lattice" { let (catalog, policy) = lattice_profile();
        vec![LatticeReceiverProfile { catalog, policy }] } else { vec![] };
    let policies = DerivationReceiverPolicies::new(vec![policy], lattice);
    let outbound_manifest = peer_manifest(&a);
    a.engine.enable(outbound_manifest, a.sync_storage.clone()).unwrap();
    let mut receiving_manifest = peer_manifest(&b);
    receiving_manifest.post_apply_integrity_hook = hook;
    b.engine.enable(receiving_manifest, b.sync_storage.clone()).unwrap();
    let family = HyperplaneFamilySpec::new(14);
    a.engine.pair(&b.engine, family).unwrap();
    b.engine.pair(&a.engine, family).unwrap();
    (a, b, source_id, result_id, policies)
}

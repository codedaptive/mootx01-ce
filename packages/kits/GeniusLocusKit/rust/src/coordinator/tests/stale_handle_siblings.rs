// codechi:test rit
//! Stale handles are refused without mounting a queue or storing a transport; the two owed
//! reads (basis_retrain_owed, encode_unqueued_owed) answer their defaults instead.
//! It reads `serve_transports`, which is private to the coordinator, and `dreaming_queues`,
//! which is `pub(crate)`, so it stays a lib test until a public seam exposes those registries.

use super::{support::{open_one, NOW}, *};
use crate::brain::duty_queue::{DutyKind, RetrainBasisReason};
use crate::derivations::{SourceRevision, WorkKey};
use crate::preferred_worker::{ProviderUpgradeState, ProviderUpgradeTicket, QualifiedWorkerProfile};
use crate::signal_read::SignalReadError;
use crate::derivation_receiver::DerivationReceiverPolicies;
use crate::lattice_scoring::LatticeVerbError;

#[path = "stale_handle_lattice_tests.rs"]
mod stale_handle_lattice_tests;

#[test]
fn stale_handle_verbs_refuse_and_leave_no_registry_entries() {
    let work = WorkKey::new(SourceRevision::new("estate", "source", "digest", "context"),
        "fact-extraction", "recipe", "catalog", "policy");
    let profile = QualifiedWorkerProfile {
        task_id: "fact-extraction".into(), language: "en".into(), shape_ids: Default::default(),
        package_id: "package".into(), provider_recipe_id: "recipe".into(), contract_version: 1,
        quality_profile_id: "quality".into(), rank: 1,
    };
    let ticket = ProviderUpgradeTicket::new(work.clone(), "result".into(), profile, 0).unwrap();
    let verbs = [
        "reclaim_stale_duty_jobs", "drain_duty", "enqueue_duty_retrain",
        "enqueue_duty_facts", "pay_duty_until_settled", "rebuild_all_container_centroid_lanes",
        "rebuild_container_centroids", "remove_container_centroid_sources",
        "fold_container_centroid_sources", "query_container_signal", "finish_upgrade_accepted",
        "finish_upgrade_rejected", "provider_upgrade_owed_count", "prepare_provider_upgrade_batch",
        "mount_dreaming_queue", "set_dreaming_hlc_for_testing", "claim_duty_jobs", "query_arctic_signal", "query_scoped_lsa",
        "rebuild_wing_lsa", "rebuild_wing_lexicon", "basis_retrain_owed", "encode_unqueued_owed", "encode_owed_fact_vectors",
        "prepare_fact_extraction_batch", "local_execution_eligibility", "preferred_producer_status",
    ];
    let mut failures = Vec::new();
    for state in ["closed", "never opened"] {
        for verb in verbs {
            // Isolate each row so a leaked queue cannot mask or contaminate another verb.
            let (mut kit, closed) = open_one();
            kit.close(&closed).unwrap();
            let handle = if state == "closed" { closed } else { EstateHandle::new([7; 16], 0, 100).unwrap() };
            let not_open = GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid };
            let signal_error = SignalReadError::Underlying(format!(
                "estate {:X} is not open in this kit", uuid::Uuid::from_bytes(handle.estate_uuid).hyphenated()
            ));
            let string_error = "estate not open".to_string();
            macro_rules! check {
                ($call:expr, $error:expr) => {{
                    let got = $call.map(|_| ());
                    (got == Err($error), format!("{got:?}"))
                }};
            }
            let (correct, got) = match verb {
                "reclaim_stale_duty_jobs" => check!(kit.reclaim_stale_duty_jobs(&handle), not_open),
                "drain_duty" => check!(kit.drain_duty(&handle, DutyKind::RetrainBasis, 0), not_open),
                "enqueue_duty_retrain" => check!(kit.enqueue_retrain_basis(&handle, RetrainBasisReason::CensusDebt, 0), not_open),
                "enqueue_duty_facts" => check!(kit.enqueue_duty(&handle, DutyKind::FactsBackfill, 0), not_open),
                "pay_duty_until_settled" => check!(kit.pay_duty_until_settled(&handle, DutyKind::RetrainBasis, 0), not_open),
                "rebuild_all_container_centroid_lanes" => check!(kit.rebuild_all_container_centroid_lanes(&handle, 0, 100), signal_error),
                "rebuild_container_centroids" => check!(kit.rebuild_container_centroids(&handle, 0, 100), signal_error),
                "remove_container_centroid_sources" => check!(kit.remove_container_centroid_sources(&handle, &["source".into()], 0), signal_error),
                "fold_container_centroid_sources" => check!(kit.fold_container_centroid_sources(&handle, &["source".into()], 0), signal_error),
                "query_container_signal" => check!(kit.query_container_signal(&handle, "query", &Filter::Unconfirmed, 1, None), signal_error),
                "finish_upgrade_accepted" => check!(kit.finish_provider_upgrade(&handle, &ticket, ProviderUpgradeState::Accepted, 0), string_error),
                "finish_upgrade_rejected" => check!(kit.finish_provider_upgrade(&handle, &ticket, ProviderUpgradeState::Rejected, 0), string_error),
                "provider_upgrade_owed_count" => check!(kit.provider_upgrade_owed_count(&handle, "fact-extraction"), string_error),
                "prepare_provider_upgrade_batch" => check!(kit.prepare_provider_upgrade_batch(&handle, "fact-extraction", 1, 0), string_error),
                "mount_dreaming_queue" => { kit.mount_dreaming_queue(&handle); (true, "()".into()) },
                // The HLC lives in the dreaming_queues tuple, so the queue check below covers it.
                "set_dreaming_hlc_for_testing" => {
                    kit.set_dreaming_hlc_for_testing(&handle, substrate_types::hlc::HLCGenerator::new(7));
                    (true, "()".into())
                },
                "claim_duty_jobs" => check!(kit.claim_duty_jobs(&handle, DutyKind::RetrainBasis, 0), not_open),
                "query_arctic_signal" => check!(kit.query_arctic_signal(&handle, "query", &Filter::Unconfirmed, 1, None), signal_error),
                "query_scoped_lsa" => check!(kit.query_scoped_lsa(&handle, "query", &["wing".into()], &Filter::Unconfirmed, 1, None, None), signal_error),
                "rebuild_wing_lsa" => check!(kit.rebuild_wing_lsa(&handle, "wing", 0, 100), signal_error),
                "rebuild_wing_lexicon" => check!(kit.rebuild_wing_lexicon(&handle, "wing", 0, 100), signal_error),
                "basis_retrain_owed" => {
                    let got = kit.basis_retrain_owed(&handle);
                    (got == Ok(false), format!("{got:?}"))
                },
                "encode_unqueued_owed" => {
                    let got = kit.encode_unqueued_owed(&handle);
                    (got == Ok(0), format!("{got:?}"))
                },
                "encode_owed_fact_vectors" => check!(kit.encode_owed_fact_vectors(&handle, 0), not_open),
                // The fact-extraction gate resolves the handle before it reads the
                // estate's feature_preference.fact-extraction row (spec B-2).
                "prepare_fact_extraction_batch" => check!(kit.prepare_fact_extraction_batch(&handle, 16, NOW), not_open),
                "local_execution_eligibility" => check!(kit.local_execution_eligibility(&handle, "fact-extraction",
                    crate::local_execution_eligibility::LocalExecutionRequest::BackgroundBatch), not_open),
                "preferred_producer_status" => check!(kit.preferred_producer_status(&handle, &work, &Default::default(), 0, NOW), not_open),
                _ => unreachable!(),
            };
            let queue = kit.dreaming_queues.borrow().contains_key(&handle);
            let transport = kit.serve_transports.borrow().contains_key(&handle);
            if !correct || queue || transport {
                failures.push(format!("{state}, {verb}: got {got}, queue={queue}, transport={transport}"));
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn stale_handle_transport_setter_keeps_stdio_and_stores_nothing() {
    let mut failures = Vec::new();
    for state in ["closed", "never opened"] {
        let (mut kit, closed) = open_one();
        kit.close(&closed).unwrap();
        let handle = if state == "closed" { closed } else { EstateHandle::new([7; 16], 0, 100).unwrap() };
        kit.set_serve_transport(&handle, ServeTransport::Resident);
        let got = kit.serve_transport(&handle);
        let stored = kit.serve_transports.borrow().contains_key(&handle);
        if got != ServeTransport::Stdio || stored {
            failures.push(format!("{state}: transport={got:?}, stored={stored}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn census_closed_handle_duty_batch_ran() {
    let (mut kit, handle) = open_one();
    kit.registry.remove(&handle);
    kit.duty_batch_ran(&handle, DutyKind::SpanEncode);
    assert!(kit.duty_census(&handle).is_none());
}

#[test]
fn census_closed_handle_duty_batch_paid() {
    let (mut kit, handle) = open_one();
    kit.registry.remove(&handle);
    kit.duty_batch_paid(&handle, DutyKind::SpanEncode, 1);
    assert!(kit.duty_census(&handle).is_none());
}

#[test]
fn census_closed_handle_retain_owed_scopes() {
    let (mut kit, handle) = open_one();
    kit.registry.remove(&handle);
    kit.retain_owed_scopes(&handle, DutyKind::RoomTopics, vec!["room".into()]);
    assert!(kit.duty_census(&handle).is_none());
}

#[test]
fn census_closed_handle_duty_scope_paid() {
    let (mut kit, handle) = open_one();
    kit.registry.remove(&handle);
    kit.duty_scope_paid(&handle, DutyKind::RoomTopics, "room");
    assert!(kit.duty_census(&handle).is_none());
}

#[test]
fn census_closed_handle_duty_scope_refused() {
    let (mut kit, handle) = open_one();
    kit.registry.remove(&handle);
    kit.duty_scope_refused(&handle, DutyKind::RoomTopics, "room");
    assert!(kit.duty_census(&handle).is_none());
}

#[test]
fn census_closed_handle_duty_debt_reading() {
    let (mut kit, handle) = open_one();
    kit.registry.remove(&handle);
    // the answer is not asserted: this pins only that no census is created
    let _ = kit.duty_debt_at(&handle, DutyKind::SpanEncode, NOW);
    assert!(kit.duty_census(&handle).is_none());
}

#[test]
fn open_check_registry_apply_active_lattice_scores() {
    let (mut kit, handle) = open_one();
    assert!(kit.storages.contains_key(&handle));
    kit.registry.remove(&handle);
    let result = kit.apply_active_lattice_scores(&handle, &[], "actor", 1);
    assert_eq!(result.err(), Some(LatticeVerbError::EstateNotOpen { estate_uuid: handle.estate_uuid }));
}

#[test]
fn open_check_registry_reconcile_derived_artifacts() {
    let (mut kit, handle) = open_one();
    let checkpoints = kit.fact_checkpoints(&handle).unwrap();
    let job = queuekit::JobId("cursor".into());
    let stream = queuekit::StreamId("p14-derivation-acceptance".into());
    checkpoints.compare_and_swap(&job, &stream, None, b"sentinel",
        queuekit::HLC { physical_time: 1, logical_count: 0, node_id: 0 }).unwrap();
    assert!(kit.storages.contains_key(&handle));
    kit.registry.remove(&handle);
    let result = kit.reconcile_derived_artifacts(&handle, 1, 1, &DerivationReceiverPolicies::default());
    assert_eq!(checkpoints.read(&job, &stream).unwrap().as_deref(), Some(b"sentinel".as_slice()));
    let error = result.err().unwrap();
    assert!(error == "estate not open" || error == format!("estate {:X} is not open in this kit", uuid::Uuid::from_bytes(handle.estate_uuid).hyphenated()), "{error}");
}

#[test]
fn open_check_registry_rewind_derivation_acceptance() {
    let (mut kit, handle) = open_one();
    let checkpoints = kit.fact_checkpoints(&handle).unwrap();
    let job = queuekit::JobId("cursor".into());
    let stream = queuekit::StreamId("p14-derivation-acceptance".into());
    checkpoints.compare_and_swap(&job, &stream, None, b"sentinel",
        queuekit::HLC { physical_time: 1, logical_count: 0, node_id: 0 }).unwrap();
    assert!(kit.storages.contains_key(&handle));
    kit.registry.remove(&handle);
    let result = kit.rewind_derivation_acceptance(&handle);
    assert_eq!(checkpoints.read(&job, &stream).unwrap().as_deref(), Some(b"sentinel".as_slice()));
    let error = result.err().unwrap();
    assert!(error == "estate not open" || error == format!("estate {:X} is not open in this kit", uuid::Uuid::from_bytes(handle.estate_uuid).hyphenated()), "{error}");
}

#[test]
fn census_closed_handle_record_retrain_outcome_existing() {
    use crate::brain::duty_census::DutyCensus;
    let (mut kit, handle) = open_one();
    let mut census = DutyCensus::default();
    census.cursor = Some(substrate_types::hlc::HLC { physical_time: 1, logical_count: 0, node_id: 0 });
    census.counts.insert(DutyKind::RetrainBasis, 17);
    kit.duty_census.borrow_mut().insert(handle, census);
    kit.basis_retrain_began(&handle);
    kit.registry.remove(&handle);
    kit.record_retrain_outcome(&handle, true);
    let census = kit.duty_census(&handle).unwrap();
    assert_eq!(census.counts, [(DutyKind::RetrainBasis, 17)].into());
    assert_eq!(census.dirty, DutyKind::ALL.iter().copied().collect());
    assert_eq!(census.cursor, Some(substrate_types::hlc::HLC { physical_time: 1, logical_count: 0, node_id: 0 }));
    assert!(census.readings.is_empty());
    assert!(census.owed_scopes.is_empty());
    assert!(census.refused_scopes.is_empty());
    assert!(!kit.retrain_entry_census_cursors.borrow().contains_key(&handle));
    assert!(!kit.last_reindex_completed.borrow().contains_key(&handle));
}

#[test]
fn open_check_registry_seed_default_encoder_model_if_absent() {
    let (mut kit, handle) = open_one();
    let models = locus_kit::encoder_model_store::EncoderModelStore::new(kit.storages.get(&handle).unwrap().clone());
    assert!(models.active().unwrap().is_none());
    kit.registry.remove(&handle);
    let result = kit.seed_default_encoder_model_if_absent(&handle);
    assert!(matches!(result, Err(VerbDispatchError::EstateNotOpen { .. })));
    assert!(models.active().unwrap().is_none());
}

#[test]
fn open_check_registry_register_provider() {
    use crate::preferred_worker::{PreferredWorkerStore, ProviderRegistration, WorkerReadiness, WorkerResourceClass};
    let (mut kit, handle) = open_one();
    let storage = kit.storages.get(&handle).unwrap().clone();
    storage.open(&PreferredWorkerStore::schema_declaration()).unwrap();
    let registrations = PreferredWorkerStore::new(storage);
    let registration = ProviderRegistration {
        id: "00000000-0000-4000-8000-000000000001".into(), device_id: "phone".into(),
        task_id: "fact-extraction".into(), package_id: "fixture".into(), provider_recipe_id: "recipe".into(),
        contract_version: 1, quality_profile_id: "quality".into(), language_set: vec!["en".into()],
        shape_ids: vec!["legacy.extract_all".into()], authorized_scope_ref: "scope".into(),
        resource_class: WorkerResourceClass::Mobile, readiness: WorkerReadiness::LazyReady,
        issued_at: 1, expires_at: 1001, record_revision: queuekit::HLC { physical_time: 1, logical_count: 0, node_id: 0 },
    };
    kit.registry.remove(&handle);
    let result = kit.register_provider(&handle, &registration, 1);
    assert!(registrations.registrations("fact-extraction").unwrap().is_empty());
    assert_eq!(result.err().as_deref(), Some("estate not open"));
}

#[test]
fn open_check_registry_activate_fact_extractor() {
    use fact_extraction_kit::{FactExtractorKind, FactExtractorModelSpec};
    let (mut kit, handle) = open_one();
    let models = locus_kit::fact_extractor_model_store::FactExtractorModelStore::new(kit.storages.get(&handle).unwrap().clone());
    assert!(models.active().unwrap().is_none());
    let extractor = support::WindowExtractor(FactExtractorModelSpec {
        provider_id: "fixture".into(), model_id: "fixture".into(), model_version: "1".into(),
        schema_version: "kgfact-extraction-v1".into(), extractor_kind: FactExtractorKind::SpecializedModel,
        maximum_input_characters: 16000, maximum_facts_per_source: 8,
    });
    kit.registry.remove(&handle);
    let result = kit.activate_fact_extractor(Arc::new(extractor), "recipe", &handle);
    assert!(models.active().unwrap().is_none());
    assert!(!kit.fact_extractors.contains_key(&handle));
    assert!(matches!(result, Err(GeniusLocusKitError::EstateNotOpen { .. })));
}

#[test]
fn open_check_registry_activate_lattice_scorer() {
    use lattice_lib::lattice_scoring::{LatticeLabel, LatticeLabelCatalog};
    use crate::lattice_scoring::LatticeScorerActivation;
    use crate::lattice_suggestion_adapter::LatticeScorePolicy;
    let (mut kit, handle) = open_one();
    let catalog = LatticeLabelCatalog::new("catalog", &"a".repeat(64), "en", 1,
        vec![LatticeLabel::new("500", "fdc:500", "Science", vec!["000".into(), "500".into()])]);
    let policy = LatticeScorePolicy { catalog_id: catalog.catalog_id.clone(), policy_revision: "v1".into(),
        quality_ranks: [("quality".into(), 1)].into(), minimum_score_by_profile: [("quality".into(), 0.85)].into() };
    kit.registry.remove(&handle);
    let result = kit.activate_lattice_scorer(&handle, LatticeScorerActivation { scorer: Arc::new(support::WindowScorer), catalog, policy });
    assert!(!kit.lattice_scorers.contains_key(&handle));
    assert_eq!(result.err().as_deref(), Some("estate not open"));
}

#[test]
fn open_check_registry_append_sensitivity_audit_entry() {
    let (mut kit, handle) = open_one();
    let entries_before = kit.audit_logs.get(&handle).map(|log| log.count());
    // A closed handle: no registry entry and no retained storage. The registry
    // check answers first (INTERFACE: EstateNotOpen for a stale handle).
    kit.registry.remove(&handle);
    kit.storages.remove(&handle);
    let result = kit.append_sensitivity_audit_entry(
        &handle,
        crate::audit::UnifiedAuditVerb::SensitivityGrantDenied,
        Uuid::new_v4(),
        "restricted",
        crate::audit::UnifiedAuditValue::Null,
        crate::audit::UnifiedAuditValue::Null,
        1,
    );
    assert_eq!(result, Err(GeniusLocusKitError::EstateNotOpen { estate_uuid: handle.estate_uuid }));
    assert_eq!(kit.audit_logs.get(&handle).map(|log| log.count()), entries_before);
}

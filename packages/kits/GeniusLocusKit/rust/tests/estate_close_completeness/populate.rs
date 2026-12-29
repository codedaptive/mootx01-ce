//! Fills every per-estate registry a public call or a test seam reaches on a
//! provisioned writable estate, for the registries test. Order matters in one place: every registration bumps
//! the recall generation and drops the union-best fetch cache, so the recall
//! that fills the cache runs after the last of them.

use std::sync::Arc;

use corpus_kit::encoder::{CrossEncoderProfile, PlacementUnit};
use corpus_kit::{CorpusRetrainingProgress, RetrainingPhase};
use genius_locus_kit::brain::duty_queue::{DutyKind, DutyLimits, RetrainBasisReason};
use genius_locus_kit::coordinator::{CentroidRebuildProgress, ServeTransport};
use genius_locus_kit::encoder_compute_units::{EncoderComputeUnits, EncoderLane};
use genius_locus_kit::intake::set_facts_backfill_page_size_for_testing;
use genius_locus_kit::lattice_scoring::LatticeScorerActivation;
use genius_locus_kit::local_execution_eligibility::{
    LocalExecutionInput, LocalLifecycleState, LocalPowerState, LocalThermalState,
};
use genius_locus_kit::preferred_worker::{CoordinationPolicy, WorkerResourceClass};
use genius_locus_kit::preferred_worker_control::PreferredWorkerConfiguration;
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use genius_locus_kit::span_rerank::{SpanEncoderQuerySeam, SynapseSpanVectorReader};
use genius_locus_kit::{EstateCoordinator, EstateHandle, MatrixTier};
use locus_kit::filter::{Filter, RecallFrame};
use locus_kit::kg_fact::KGFactOrigin;

use crate::fixed_directory_resolver::FixedDirectoryResolver;

use super::stubs::*;
use super::support::{debt_frame, StubGraphCache, StubPreferenceStore, UnavailableProducer, NOW};

const NOW_MILLIS: i64 = NOW * 1000;

pub(super) fn populate(coord: &mut EstateCoordinator, h: &EstateHandle) {
    register_stubs(coord, h);
    file_and_sweep_facts(coord, h);
    queue_duties(coord, h);
    hold_facts_backfill_cursor(coord, h);
    coord.recall_scored(h, recall_request(), NOW_MILLIS).expect("union-best recall");
    #[cfg(feature = "developer")]
    coord.configure_signal_log(h, Some("close-completeness-signals.jsonl".into()), None);
}

fn register_stubs(coord: &mut EstateCoordinator, h: &EstateHandle) {
    coord.register_subject_producer(h, Arc::new(UnavailableProducer)).expect("producer");
    coord.register_graph_cache(h, Arc::new(StubGraphCache));
    coord.register_preference_store(h, Arc::new(StubPreferenceStore));
    coord.register_sync_engine(h, Box::new(convergence_kit::NoSyncEngine::new()), "none").expect("sync engine");
    coord.register_matrix_tier(h, MatrixTier::new());
    coord.install_recall_settings(h).expect("recall settings");
    coord.matrix_refresh_owner_for_test(h).expect("matrix refresh worker");
    let encoder: Arc<dyn corpus_kit::encoder::SpanEncoder> = Arc::new(StubSpanEncoder::new());
    // Through the seam, so the estate's span-encoder lane is made too.
    coord.install_span_encoder_for_testing(h, Arc::clone(&encoder));
    let vectors = coord.vector_store_for(h).expect("provision registers a vector store");
    coord.register_span_rerank(h, Arc::new(SpanEncoderQuerySeam(encoder)), Arc::new(SynapseSpanVectorReader(vectors)), 4);
    coord.register_pair_scorer(h, Arc::new(StubPairScorer(CrossEncoderProfile::minilm_l6())));
    // Bulk lanes on another unit than recall get encoders of their own.
    coord.set_encoder_compute_units(EncoderComputeUnits { compute: PlacementUnit::NeuralEngine, bulk: PlacementUnit::Cpu });
    coord.set_model_directory_resolver(Box::new(FixedDirectoryResolver(std::env::temp_dir())));
    coord.install_span_encoder_maker(Some(Box::new(|_, _, _, _| Ok(Arc::new(StubSpanEncoder::new())))));
    coord.span_encoder_for_lane(h, EncoderLane::Bulk, NOW_MILLIS).expect("bulk span encoder");
    #[cfg(feature = "cross-encoder")]
    {
        coord.install_pair_scorer_maker(Some(Box::new(|profile, _, _| Ok(Arc::new(StubPairScorer(profile.clone()))))));
        coord.pair_scorer_for(h, NOW_MILLIS, EncoderLane::Bulk).expect("bulk pair scorer");
    }
    coord.activate_fact_extractor(Arc::new(StubFactExtractor::new()), "close-completeness-recipe", h).expect("extractor");
    coord.permit_fact_extraction_for_testing(h, NOW_MILLIS).expect("permit fact extraction");
    coord.activate_fact_qualifier(Arc::new(StubQualifier), qualification_policy(), Some("en".into()), h).expect("qualifier");
    coord
        .activate_lattice_scorer(h, LatticeScorerActivation {
            scorer: Arc::new(StubLatticeScorer), catalog: lattice_catalog(), policy: lattice_policy(),
        })
        .expect("lattice scorer");
    coord
        .configure_preferred_worker(h, PreferredWorkerConfiguration {
            local_device_id: "phone".into(), language: "en".into(), authorized_scope_ref: "scope".into(),
            catalog: vec![], resource_class: WorkerResourceClass::Mobile, policy: CoordinationPolicy::default(),
        })
        .expect("preferred worker");
    coord
        .set_local_execution_input_provider(h, Some(Arc::new(|| LocalExecutionInput {
            resource_class: WorkerResourceClass::Mobile, thermal: LocalThermalState::Nominal,
            power: LocalPowerState::External, lifecycle: LocalLifecycleState::Foreground, low_power_mode: false,
        })))
        .expect("local execution input");
    coord.set_serve_transport(h, ServeTransport::Resident);
    coord.set_rebuild_progress_observer(h, Some(Arc::new(|_| {})));
    coord.set_centroid_rebuild_progress_observer(h, Some(Arc::new(|_: &CentroidRebuildProgress| {})));
    coord.configure_duty_limits(h, DutyLimits { fact_extraction_batch: 4, ..DutyLimits::default() });
    coord.encode_unqueued_owed(h).expect("encode owed count");
    coord.anomaly_sweep_owed_containers(h, NOW_MILLIS).expect("anomaly owed containers").expect("listed");
    coord.reindex_corpus(h, NOW_MILLIS).expect("reindex");
    // A retrain begun and not yet recorded holds its entry census cursor.
    coord.basis_retrain_began(h);
    let _span = coord.open_derived_rebuild_span(h);
    coord.record_rebuild_progress(h, CorpusRetrainingProgress {
        phase: RetrainingPhase::Training, model_id: "close-completeness".into(), done: 1, total: 2,
    });
}

/// One retired fact holding vectors and one fact owing them, so a fact batch
/// of one moves both cursors.
fn file_and_sweep_facts(coord: &EstateCoordinator, h: &EstateHandle) {
    let file = |id: &str| {
        coord
            .add_kg_fact_with_id_and_origin(h, id, "alpha project", "is owned by", "the beta team", "",
                &KGFactOrigin::default(), NOW)
            .expect("file fact");
    };
    file("fact-retired");
    coord.estate_for(h).unwrap().withdraw_kg_fact("fact-retired", "test", None, NOW).expect("withdraw");
    coord.begin_deferred_fact_vectors(h).unwrap();
    file("fact-owed");
    let vectors = coord.vector_store_for(h).expect("vector store");
    coord
        .run_fact_vector_batch(h, Some(&StubSpanEncoder::new()), &vectors, 1, NOW)
        .expect("fact vector batch");
    coord.begin_fact_vector_pass(h).expect("fact vector pass");
    // Captured through LocusKit, so no corpus encode is queued before the recall.
    coord.estate_for(h).unwrap().capture(debt_frame(1), NOW).expect("capture");
    coord.subject_backfill_sweep(h, 10, NOW).expect_err("an unavailable producer ends the sweep");
}

fn queue_duties(coord: &EstateCoordinator, h: &EstateHandle) {
    assert!(coord.enqueue_retrain_basis(h, RetrainBasisReason::CensusDebt, NOW_MILLIS).expect("enqueue retrain"));
    assert!(coord.enqueue_duty(h, DutyKind::FactsBackfill, NOW_MILLIS).expect("enqueue backfill"));
    assert!(!coord.claim_duty_jobs(h, DutyKind::RetrainBasis, NOW_MILLIS).expect("claim").is_empty());
    coord.enqueue_retrain_basis(h, RetrainBasisReason::VocabularyDrift, NOW_MILLIS).expect("hold a retrain reason");
}

fn hold_facts_backfill_cursor(coord: &mut EstateCoordinator, h: &EstateHandle) {
    set_facts_backfill_page_size_for_testing(Some(1));
    let report = coord.drain_duty(h, DutyKind::FactsBackfill, NOW_MILLIS).expect("facts backfill drain");
    set_facts_backfill_page_size_for_testing(None);
    assert_eq!(report.remaining_debt, 1, "a full first page holds the facts backfill cursor");
}

fn qualification_policy() -> fact_extraction_kit::FactQualificationPolicy {
    fact_extraction_kit::FactQualificationPolicy {
        mode: fact_extraction_kit::FactQualificationMode::Shadow, profile_id: "close-completeness-en-v1".into(),
        qualified_for_filtering: true, languages: vec!["en".into()], positive_threshold: 0.8,
        negative_threshold: 0.2,
    }
}

fn recall_request() -> GLKRecallRequest {
    GLKRecallRequest::new(RecallFrame::new(vec![Filter::Unconfirmed]), GLKRecallMode::UnionBest,
        GLKRecallScoring::MatrixAware, 10, RecallFallbackPolicy::AllowDegraded, RecallOrigin::Internal)
        .with_query_text("debt")
}

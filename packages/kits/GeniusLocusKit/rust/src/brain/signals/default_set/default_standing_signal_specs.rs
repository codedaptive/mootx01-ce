// brain/signals/default_set/default_standing_signal_specs.rs — builds the
// standing signal specs in registration order. Over 150 lines: the function
// is 136 lines under a 44-line doc comment, and cutting it needs a logic edit.
use std::sync::Arc;
use synapsekit::VectorStore;
use crate::brain::conflict_projection_sweep::ConflictTunnelProposalReport;
use crate::brain::consolidation_cycle::ConsolidationSweepReport;
use crate::brain::end_of_day_tournament::TournamentReport;
use crate::brain::scheduler::api::SignalSpec;
use crate::brain::signals::{
    AnomalySweepSignal, ByReferenceValiditySignal, ConsolidationSignal,
    ContradictionScoutSignal, ContradictionSweepSignal, DecaySweepSignal, DreamingSignal,
    EndOfDayTournamentSignal, FactExtractionSignal, MaintenanceSignal, SpanEncodeSignal, TemporalCausalitySignal,
    TrainingSignal, VectorSimilaritySignal,
};
/// Build a fresh set of default specs in registration order.
///
/// `vector_store` and `model_id` are forwarded to
/// `VectorSimilaritySignal::spec` so the signal can query real row
/// embeddings on each fire. `corpus` is the estate's Corpus,
/// when registered (`EstateCoordinator::corpus_for`); it enables the signal's
/// corpus lane (drawer-keyed rows under the corpus's own model ID).
/// `index_state` is that Corpus's index state
/// (`EstateCoordinator::corpus_index_state_for`); it travels with `corpus` and
/// makes the signal drop CorpusKit-tombstoned drawers from its probes and
/// neighbours. `None` filters nothing.
///
/// `hunt_cycle`, `anomaly_cycle`, `span_encode_cycle`, and
/// `fact_extraction_cycle` are optional live closures for signals 10, 12, 13,
/// and 14 respectively. When `Some`, the live
/// `spec(…)` factory is used so the resident's real `EstateCoordinator`
/// methods are called on each fire. When `None`, the diagnostic-only
/// `default_spec()` is used (no-op, correct for test contexts and callers
/// that have not yet wired a live estate).
///
/// `maintenance_cycle`, `decay_cycle` and `by_reference_cycle` are the
/// maintenance-family closures (one category of the NeuronKit maintenance
/// engine each, returning that category's candidate count). Gated together
/// on the `maintenance` preference: `Some` pushes the live `spec`, `None`
/// pushes nothing.
///
/// `consolidation_cycle` and `contradiction_sweep_cycle` are the other two
/// preference-gated closures. `Some` pushes the live
/// `ConsolidationSignal::spec` / `ContradictionSweepSignal::spec`; `None`
/// pushes nothing, so neither signal exists on the scheduler. The host
/// passes `None` when the estate's `consolidation` / `contradiction_sweep`
/// preference is `Off`.
///
/// `fold_cycle`, `training_cycle` and `tournament_cycle` are the
/// adaptive-recall trio: the T-population fold (signal 7), the
/// training-daemon tick (signal 9) and the daily end-of-day tournament
/// (`EstateCoordinator::end_of_day_tournament`, which folds the day's recall
/// traces into `recall_ratings`). Gated together on the `adaptive_recall`
/// preference: `Some` pushes the live `TemporalCausalitySignal::spec` /
/// `TrainingSignal::spec` / `EndOfDayTournamentSignal::spec`, `None` pushes
/// nothing.
///
/// Each call mints new `Arc<dyn Fn>` closures so the conformance gate
/// can register them against multiple scheduler instances independently.
pub fn default_standing_signal_specs(
    vector_store: Arc<VectorStore>,
    model_id: impl Into<String>,
    corpus: Option<Arc<corpus_kit::CorpusContentEngine>>,
    index_state: Option<Arc<corpus_kit::CorpusIndexStateStore>>,
    hunt_cycle: Option<Arc<dyn Fn() -> Result<(usize, usize), String> + Send + Sync>>,
    anomaly_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
    span_encode_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
    fact_extraction_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
    consolidation_cycle: Option<
        Arc<dyn Fn() -> Result<ConsolidationSweepReport, String> + Send + Sync>,
    >,
    contradiction_sweep_cycle: Option<
        Arc<dyn Fn() -> Result<ConflictTunnelProposalReport, String> + Send + Sync>,
    >,
    maintenance_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
    decay_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
    by_reference_cycle: Option<Arc<dyn Fn() -> Result<i64, String> + Send + Sync>>,
    fold_cycle: Option<Arc<dyn Fn() -> Result<(), String> + Send + Sync>>,
    training_cycle: Option<Arc<dyn Fn() -> Result<String, String> + Send + Sync>>,
    tournament_cycle: Option<Arc<dyn Fn() -> Result<TournamentReport, String> + Send + Sync>>,
) -> Vec<SignalSpec> {
    // Signal 10: ContradictionScoutSignal. Use the live hunt closure when
    // provided; fall back to the diagnostic no-op.
    //
    // The `dyn Fn` inside the Arc is not Sized, so we wrap it in a concrete
    // closure that calls the inner Arc — this gives spec<F> a concrete F: Sized.
    let scout_spec = match hunt_cycle {
        Some(f) => ContradictionScoutSignal::spec(Arc::new(move || f())),
        None => ContradictionScoutSignal::default_spec(),
    };
    // Signal 12: AnomalySweepSignal. Use the live anomaly closure when
    // provided; fall back to the diagnostic no-op.
    //
    // Same Sized-wrapping pattern as the hunt closure above.
    let anomaly_spec = match anomaly_cycle {
        Some(f) => AnomalySweepSignal::spec(Arc::new(move || f())),
        None => AnomalySweepSignal::default_spec(),
    };
    // Signal 13: SpanEncodeSignal (ENCODER_RERANK_CONTRACT §10). Use the live
    // span-encode closure when provided; fall back to the diagnostic no-op.
    // REM-ALPHA cadence (30 s).
    //
    // Same Sized-wrapping pattern as the hunt and anomaly closures above.
    let span_encode_spec = match span_encode_cycle {
        Some(f) => SpanEncodeSignal::spec(Arc::new(move || f())),
        None => SpanEncodeSignal::default_spec(),
    };
    let fact_extraction_spec = match fact_extraction_cycle {
        Some(f) => FactExtractionSignal::spec(Arc::new(move || f())),
        None => FactExtractionSignal::default_spec(),
    };
    let mut specs = vec![
        // No daemon is wired here: report that no cycle ran. Callers with a
        // live DreamingDaemon register DreamingSignal::spec instead.
        DreamingSignal::default_spec(),
        // The estate's Corpus (when registered) enables the signal's
        // corpus lane — drawer-keyed rows under the corpus's own model ID,
        // the only vector-row population production estates hold. Without
        // it, the signal scans only `model_id` rows and finds nothing on a
        // real install.
        // The Corpus's index state (when registered) makes the signal drop
        // CorpusKit-tombstoned drawers from its probes and neighbours.
        VectorSimilaritySignal::spec(
            vector_store,
            model_id.into(),
            VectorSimilaritySignal::DEFAULT_PROXIMITY_THRESHOLD,
            VectorSimilaritySignal::DEFAULT_PROBE_LIMIT,
            corpus,
            index_state,
            None, // edge_checker: DB-level uniqueness (LocusKit v10) prevents
                  // duplicates; wire a checker for production frame-churn reduction.
        ),
        // Signal 10: ContradictionScoutSignal — live or no-op per hunt_cycle above.
        scout_spec,
    ];
    // Signal 11: ConsolidationSignal — daily maintenance-window fire running
    // one bounded consolidation sweep (EstateCoordinator::consolidation_sweep_report).
    // Preference-gated: pushed only when the host passes a live cycle; with
    // `None` the signal is not registered, so an opted-out estate never
    // schedules it. Same Sized-wrapping pattern as the closures above.
    if let Some(f) = consolidation_cycle {
        specs.push(ConsolidationSignal::spec(Arc::new(move || f())));
    }
    specs.extend([
        // Signal 12: AnomalySweepSignal — live or no-op per anomaly_cycle above.
        anomaly_spec,
        // Signal 13: SpanEncodeSignal (ENCODER_RERANK_CONTRACT §10) — live or no-op
        // per span_encode_cycle above. REM-ALPHA (30 s) drain that encodes drawers
        // with bit 27 clear into int8 span rows (vectors_v6) and sets bit 27
        // (spanIndexed, contract §5) on success.
        span_encode_spec,
        // Signal 14: explicitly activated distilled-fact duty. Default
        // registration is inert; hosts with a runtime register the live spec.
        fact_extraction_spec,
    ]);
    // ContradictionSweepSignal: tiered conflict-tunnel proposer
    // (EstateCoordinator::propose_conflict_tunnels). Preference-gated like
    // consolidation: pushed only when the host passes a live cycle.
    if let Some(f) = contradiction_sweep_cycle {
        specs.push(ContradictionSweepSignal::spec(Arc::new(move || f())));
    }
    // Maintenance family: each signal runs one category of the NeuronKit
    // maintenance engine on its own cadence. Preference-gated on `maintenance`: the host
    // passes live cycles over the governor's engine only when the preference
    // is not `Off`; with `None` nothing is registered.
    if let Some(f) = maintenance_cycle {
        specs.push(MaintenanceSignal::spec(Arc::new(move || f())));
    }
    if let Some(f) = decay_cycle {
        specs.push(DecaySweepSignal::spec(Arc::new(move || f())));
    }
    if let Some(f) = by_reference_cycle {
        specs.push(ByReferenceValiditySignal::spec(Arc::new(move || f())));
    }
    // Adaptive-recall trio: signal 7 (T-population fold over the
    // audit tail, `EstateCoordinator::run_temporal_causality_fold`),
    // signal 9 (training-daemon tick,
    // `EstateCoordinator::run_training_tick`; the daemon's threshold gate
    // keeps the tick dormant below the transition threshold) and the daily
    // end-of-day tournament (`EstateCoordinator::end_of_day_tournament`,
    // folding the day's recall traces into `recall_ratings`). Preference-
    // gated on `adaptive_recall`: pushed only when the resident passes a
    // live cycle; with `None` nothing is registered.
    if let Some(f) = fold_cycle {
        specs.push(TemporalCausalitySignal::spec(Arc::new(move || f())));
    }
    if let Some(f) = training_cycle {
        specs.push(TrainingSignal::spec(Arc::new(move || f())));
    }
    if let Some(f) = tournament_cycle {
        specs.push(EndOfDayTournamentSignal::spec(Arc::new(move || f())));
    }
    specs
}

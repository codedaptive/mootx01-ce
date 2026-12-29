// codechi:test zit
// The default roster: stable names, cadences, the canonical order and the
// interval triggers of the always-on spec set.
// Past 150 lines: its four roster tests are one behaviour, just over the limit.

use genius_locus_kit::brain::signals::{
    AnomalySweepSignal, ContradictionScoutSignal, ContradictionSweepSignal, FactExtractionSignal,
    SpanEncodeSignal,
};
use genius_locus_kit::{
    default_standing_signal_names, default_standing_signal_specs, ByReferenceValiditySignal,
    ConsolidationSignal, DecaySweepSignal, DreamingSignal, EndOfDayTournamentSignal,
    MaintenanceSignal, SchedulerSignalTrigger as SignalTrigger, TemporalCausalitySignal,
    TrainingSignal, VectorSimilaritySignal,
};

use super::support::{make_empty_vector_store, make_scheduler, T0_NANOS};

#[test]
fn default_signal_names_and_cadences_match_swift_reference() {
    assert_eq!(DreamingSignal::SIGNAL_NAME, "dreaming-daemon");
    assert_eq!(DreamingSignal::DEFAULT_CADENCE_SECONDS, 86_400);

    assert_eq!(MaintenanceSignal::SIGNAL_NAME, "maintenance-daemon");
    assert_eq!(MaintenanceSignal::DEFAULT_CADENCE_SECONDS, 21_600);

    assert_eq!(VectorSimilaritySignal::SIGNAL_NAME, "vector-similarity");
    assert_eq!(VectorSimilaritySignal::DEFAULT_CADENCE_SECONDS, 3_600);

    assert_eq!(ContradictionScoutSignal::SIGNAL_NAME, "contradiction-scout");
    assert_eq!(ContradictionScoutSignal::DEFAULT_CADENCE_SECONDS, 86_400);

    assert_eq!(ContradictionSweepSignal::SIGNAL_NAME, "contradiction-sweep");
    assert_eq!(ContradictionSweepSignal::DEFAULT_CADENCE_SECONDS, 86_400);

    assert_eq!(DecaySweepSignal::SIGNAL_NAME, "decay-sweep");
    assert_eq!(DecaySweepSignal::DEFAULT_CADENCE_SECONDS, 86_400);

    assert_eq!(
        ByReferenceValiditySignal::SIGNAL_NAME,
        "by-reference-validity"
    );
    assert_eq!(ByReferenceValiditySignal::DEFAULT_CADENCE_SECONDS, 604_800);

    assert_eq!(
        EndOfDayTournamentSignal::SIGNAL_NAME,
        "end-of-day-tournament"
    );
    assert_eq!(EndOfDayTournamentSignal::DEFAULT_CADENCE_SECONDS, 86_400);

    assert_eq!(
        TemporalCausalitySignal::SIGNAL_NAME,
        "temporal-causality-fold"
    );
    assert_eq!(TemporalCausalitySignal::DEFAULT_CADENCE_SECONDS, 21_600,
        "temporal-causality-fold runs every six hours");

    assert_eq!(TrainingSignal::SIGNAL_NAME, "training-daemon");
    assert_eq!(TrainingSignal::DEFAULT_CADENCE_SECONDS, 21_600,
        "training-daemon runs every six hours");

    // Signal 11 — consolidation sweep (daily, D9 cadence class).
    assert_eq!(ConsolidationSignal::SIGNAL_NAME, "consolidation-sweep");
    assert_eq!(
        ConsolidationSignal::DEFAULT_CADENCE_SECONDS, 86_400,
        "consolidation-sweep runs daily per the D9 cadence spec"
    );

    assert_eq!(AnomalySweepSignal::SIGNAL_NAME, "anomaly-flag-sweep");
    assert_eq!(
        AnomalySweepSignal::DEFAULT_CADENCE_SECONDS, 86_400,
        "anomaly-flag-sweep runs daily"
    );

    // Signal 13 — span-encode drain (REM-ALPHA 30 s).
    assert_eq!(SpanEncodeSignal::SIGNAL_NAME, "span-encode");
    assert_eq!(
        SpanEncodeSignal::DEFAULT_CADENCE_SECONDS, 30,
        "span-encode drain runs every 30 s (REM-ALPHA cadence, ENCODER_RERANK_CONTRACT §10)"
    );
    assert_eq!(FactExtractionSignal::SIGNAL_NAME, "fact-extraction");
    assert_eq!(FactExtractionSignal::DEFAULT_CADENCE_SECONDS, 3_600);
}

#[test]
fn default_standing_signal_names_helper_returns_canonical_order() {
    // Keep this compile-time roster synchronized with the production helper.
    // Signal 11 (consolidation-sweep), the contradiction sweep, the
    // maintenance family (maintenance-daemon, decay-sweep,
    // by-reference-validity) and the adaptive-recall trio
    // (temporal-causality-fold, training-daemon, end-of-day-tournament) are
    // preference-gated and listed in preference_gated_standing_signal_names,
    // not here.
    // Signal 12 (anomaly-flag-sweep, P3a) follows contradiction-scout.
    // Signal 13 (span-encode, ENCODER_RERANK_CONTRACT §10): REM-ALPHA (30 s)
    // cadence; appended after anomaly-flag-sweep.
    let names = default_standing_signal_names();
    assert_eq!(
        names,
        [
            "dreaming-daemon",
            "vector-similarity",
            "contradiction-scout",
            "anomaly-flag-sweep",
            "span-encode",
            "fact-extraction",
        ]
    );
}

#[test]
fn default_standing_signal_specs_returns_six_specs_with_interval_triggers() {
    // Six always-on specs: signal 8's slot is empty (the distilled rendering
    // is computed inline at read time) and the eight preference-gated signals
    // (consolidation-sweep, contradiction-sweep, maintenance-daemon,
    // decay-sweep, by-reference-validity, temporal-causality-fold,
    // training-daemon, end-of-day-tournament) are absent because no live
    // cycle is passed. The other
    // injected cycles are None → no-op defaults.
    let store = make_empty_vector_store();
    let specs = default_standing_signal_specs(store, "test-model", None, None, None, None, None, None, None, None, None, None, None, None, None, None);
    assert_eq!(specs.len(), 6);
    for spec in &specs {
        match spec.trigger {
            SignalTrigger::Interval { .. } => {}
            _ => panic!("every standing signal is interval-driven; got {:?}", spec),
        }
    }
}

#[test]
fn registering_all_nine_default_specs_produces_nine_reports() {
    // Six always-on specs including signal 13 (SpanEncodeSignal, REM-ALPHA
    // 30 s, ENCODER_RERANK_CONTRACT §10). The "span-encode" name must appear
    // in the report; the preference-gated signals are absent with no live cycle.
    let mut scheduler = make_scheduler();
    let store = make_empty_vector_store();
    // Every injected cycle is None → no-op defaults; all eight preference-gated signals absent.
    for spec in default_standing_signal_specs(store, "test-model", None, None, None, None, None, None, None, None, None, None, None, None, None, None) {
        scheduler.register(spec, T0_NANOS);
    }
    let reports = scheduler.report();
    assert_eq!(reports.len(), 6);
    let mut names: Vec<String> = reports.iter().map(|r| r.name.clone()).collect();
    names.sort();
    let mut expected: Vec<String> = default_standing_signal_names()
        .iter()
        .map(|s| s.to_string())
        .collect();
    expected.sort();
    assert_eq!(names, expected);
    for r in &reports {
        assert_eq!(r.trigger_tag, "interval");
        assert_eq!(r.emission_count, 0);
    }
}

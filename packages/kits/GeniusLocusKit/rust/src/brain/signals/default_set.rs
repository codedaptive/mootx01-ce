// brain/signals/default_set.rs — registration helper for the standing
// signals: six always-on plus eight preference-gated (consolidation sweep,
// contradiction sweep, the maintenance family: maintenance-daemon,
// decay-sweep, by-reference-validity, and the adaptive-recall trio:
// temporal-causality-fold, training-daemon, end-of-day-tournament).
//
// Signal numbers, as cited in per-signal comments:
//   Signals 2, 5, 6  maintenance family (maintenance, decay, by-reference).
//   Signal 7     TemporalCausalitySignal (T-population fold).
//   Signal 8     Unused: the distilled rendering is computed inline at read
//                time (Encoder Rerank contract sheet §9), so no sweep signal
//                exists for it.
//   Signal 9     TrainingSignal (training daemon, driven by the governor).
//   Signal 10    ContradictionScoutSignal (content-conflict pass; the
//                hunter's background half).
//   Signal 11    ConsolidationSignal (daily, D9 cadence class).
//   Signal 12    AnomalySweepSignal (room-cohesion anomaly-flag sweep,
//                sets/clears bit 26 via z-score).
//   Signal 13    SpanEncodeSignal (REM-ALPHA 30 s span-encode drain; writes int8
//                vectors to vectors_v6, sets bit 27 spanIndexed).
//   Signal 14    FactExtractionSignal (bounded bit-28 extraction debt drain).
//   Gated        ContradictionSweepSignal (tiered conflict-tunnel
//                proposer). Registered, like signal 11, only when the host
//                passes a live cycle; the host reads the estate preference.
//
// The VectorSimilaritySignal spec is parameterized on a VectorStore (to query
// real row embeddings on each fire), the estate's Corpus, and that Corpus's
// index state (to drop CorpusKit-tombstoned drawers from its probes and
// neighbours).
//
// The consolidation sweep (signal 11), the contradiction sweep, the
// maintenance family (signals 2, 5, 6) and the adaptive-recall trio
// (signals 7, 9 and the end-of-day tournament) are preference-gated: they have no `default_spec()`,
// and the helper pushes them only when handed a live closure. The host
// reads the estate's `consolidation` / `contradiction_sweep` /
// `maintenance` / `adaptive_recall` preference and passes `None` when it
// is `Off`, so an opted-out estate carries no such signal at all. Each
// maintenance-family signal runs one category of the NeuronKit maintenance
// engine (`MaintenanceDaemon::run_cycle_scoped`) on its own cadence; the
// adaptive-recall trio runs `EstateCoordinator::run_temporal_causality_fold`,
// `EstateCoordinator::run_training_tick` and
// `EstateCoordinator::end_of_day_tournament`.
//
// The helper returns the specs as a Vec; the caller (the conformance test)
// registers them against a `SerialLaneScheduler` instance directly.

mod default_standing_signal_names;
mod default_standing_signal_specs;
mod preference_gated_standing_signal_names;

pub use default_standing_signal_names::default_standing_signal_names;
pub use default_standing_signal_specs::default_standing_signal_specs;
pub use preference_gated_standing_signal_names::preference_gated_standing_signal_names;

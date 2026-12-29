// brain/signals/mod.rs — the standing signals.
//
// Signal set: six always-on signals; the brain-layer governor drives the temporal
// causality fold (signal 7) and training (signal 9); contradiction scout
// (signal 10); consolidation sweep (signal 11); anomaly-flag sweep (signal 12,
// AnomalySweepSignal); span-encode drain (signal 13, SpanEncodeSignal,
// ENCODER_RERANK_CONTRACT §10); distilled fact extraction (signal 14,
// FactExtractionSignal); preference-gated contradiction sweep
// (ContradictionSweepSignal); the background recall-trace writer
// (RecallTraceWriteSignal, registered by the host, not in the default set).
//
// Each signal is a thin factory that produces a `SignalSpec` carrying its
// name, cadence, and emit semantics. The conformance gate in
// `tests/standing_signals_parity.rs` checks the emission classes against
// shared vectors.
//
// The signal bodies do not open a real QueueKit substrate or LocusKit recall
// surface. They emit demonstrative proposals, associations, and diagnostics,
// so the conformance gate checks the surface vocabulary and drain ordering.
// The `dreaming` signal is wired with a real daemon_cycle closure; other
// signals still emit demonstrative shapes for the conformance gate.

pub mod anomaly_sweep;
pub mod by_reference_validity;
pub mod consolidation;
pub mod contradiction_scout;
pub mod contradiction_sweep;
pub mod decay_sweep;
pub mod default_set;
pub mod dreaming;
pub mod end_of_day_tournament;
pub mod maintenance;
pub mod recall_trace_write;
pub mod span_encode;
pub mod fact_extraction;
pub mod temporal_causality;
pub mod training;
pub mod vector_similarity;

pub use anomaly_sweep::AnomalySweepSignal;
pub use by_reference_validity::ByReferenceValiditySignal;
pub use consolidation::ConsolidationSignal;
pub use contradiction_scout::ContradictionScoutSignal;
pub use contradiction_sweep::ContradictionSweepSignal;
pub use decay_sweep::DecaySweepSignal;
pub use default_set::{
    default_standing_signal_names, default_standing_signal_specs,
    preference_gated_standing_signal_names,
};
pub use dreaming::DreamingSignal;
pub use end_of_day_tournament::EndOfDayTournamentSignal;
pub use maintenance::MaintenanceSignal;
pub use recall_trace_write::RecallTraceWriteSignal;
pub use span_encode::SpanEncodeSignal;
pub use fact_extraction::FactExtractionSignal;
pub use temporal_causality::TemporalCausalitySignal;
pub use training::TrainingSignal;
pub use vector_similarity::{AssociationEdgeChecker, VectorSimilaritySignal};

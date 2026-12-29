// standing_signals_parity.rs — conformance gate for the Rust mirror
// of the standing signals (brain-layer governor ownership
// + consolidation-sweep signal 11 + anomaly-flag sweep signal 12
// + span-encode drain signal 13).
//
// Mirrors `StandingSignalsTests.swift`. The gate asserts:
//
// 1. Each signal's stable name and cadence match the Swift reference.
// 2. Each signal's spec produces the expected emission classes when
//    fired through a `SerialLaneScheduler` instance.
// 3. The default-set helper registers all six always-on signals in the canonical order.
// 4. VectorSimilaritySignal with an empty VectorStore emits only the
//    scan-summary diagnostic (zero associate emissions) — parity with
//    the Swift empty-store test.
// 5. TrainingSignal fires TrainingDaemon::run_once and emits exactly
//    one diagnostic per tick regardless of gate state.
// 6. ConsolidationSignal (signal 11): daily cadence, preference-gated (no
//    no-op spec); live spec surfaces sweep report counts.
// 7. AnomalySweepSignal (signal 12, P3a): hourly cadence, default_spec
//    emits "anomaly-flag-sweep.fired", live spec surfaces changed-drawer
//    count in "anomaly-flag-sweep.complete".
// 8. SpanEncodeSignal (signal 13, ENCODER_RERANK_CONTRACT §10): REM-ALPHA
//    (30 s) cadence, default_spec emits "span-encode.fired", live spec
//    surfaces encoded-drawer count in "span-encode.complete".

mod anomaly_sweep;
mod consolidation;
mod dreaming;
mod injected_cycles;
mod live_closures;
mod preference_gated;
mod roster;
mod support;
mod vector_similarity;

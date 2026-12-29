// glkEmit.swift
//
// Per-estate rollup telemetry for GeniusLocusKit.
//
// WHAT THIS FILE DOES
// Declares the shared inline helper `glkEmit` that wraps Intellectus.report with
// the correct construction. The metric name constants for the
// `geniuslocus.estate.*` namespace live in GLKMetricName.swift, the canonical
// source of metric names so they cannot drift across files. Actual emit call
// sites live in the RecallDirector files (`GeniusLocusKit+recall*.swift`,
// `GeniusLocusKit+hydrateHits.swift`, `GeniusLocusKit+unionBestSketch.swift`,
// GeniusLocusKit+recallFetch.swift).
//
// DESIGN: OFF-PATH IS FREE
// All emit calls use `Intellectus.report(@autoclosure)`. When monitoring is
// disabled (the default), the autoclosure is NEVER evaluated — cost is a
// single Atomic<Bool> load (~1 ns, lock-free). Estate coordination results
// are byte-identical whether monitoring is on or off.
//
// METRIC NAMESPACE
// Estate rollups use `geniuslocus.estate.*`; recall counters use `glk.recall.*`.
// Per-kit metrics use `locus.*`, `vector.*`, `corpus.*`.
//
// CALLER-SUPPLIED TIMESTAMPS
// All emit sites receive `now: Date` as a parameter per the fleet determinism
// rule (GENIUSLOCUSKIT_SPEC I-8: never call Date() inside an engine). The `ts` field is
// `now.timeIntervalSince1970`.
//
// METRICS EMITTED (one sample set per estate, tagged by estate_id):
//
//   geniuslocus.estate.mount_state_transition
//     value = 1.0 (one transition)
//     tags: estate_id, state (mounted | quiesced | draining | unmounted)
//
//   geniuslocus.estate.provision
//     value = 1.0 (one provision event)
//     tags: estate_id, kind (GLK | CorpusOnly | LocusOnly)
//
//   geniuslocus.estate.noun_count
//     value = drawer count (Double)
//     tags: estate_id
//     emitted at open() if monitoring is on — snapshot of the estate's
//     drawer count at admission time (zero for fresh estates, non-zero
//     for re-opened existing ones).
//
//   geniuslocus.estate.verb_error
//     value = 1.0 (one error event)
//     tags: estate_id, verb
//     emitted when a verb call crosses the error boundary in remap().

import Foundation
import IntellectusLib

// MARK: - Shared emit helper

/// Emit a `geniuslocus.estate.*` metric through `Intellectus`.
///
/// Wraps `Intellectus.report` so each call site is a single line. The
/// `@autoclosure` on the `Intellectus.report` call means this helper is
/// itself an ordinary (non-autoclosure) call — the autoclosure optimisation
/// lives inside `Intellectus.report(_:)`. The caller supplies `now` so no
/// clock is read inside this helper (fleet determinism rule).
///
/// - Parameters:
///   - name:  Metric name from `GLKMetricName.*`.
///   - value: The measured quantity.
///   - tags:  String key-value context. Must always include `estate_id`.
///   - now:   Caller-supplied timestamp. Converted to epoch seconds for `ts`.
@inline(__always)
func glkEmit(name: String, value: Double, tags: [String: String], now: Date) {
    Intellectus.report(.metric(
        name: name,
        value: value,
        tags: tags,
        ts: now.timeIntervalSince1970
    ))
}

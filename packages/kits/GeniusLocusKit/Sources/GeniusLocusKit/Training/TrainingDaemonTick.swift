// TrainingDaemonTick.swift
//
// The training daemon.
//
// The training daemon enriches captured content and trains the matrices,
// but only once the estate crosses the transition-count threshold defined
// by the training transition threshold.
// Below the threshold the daemon is dormant — every tick still
// surfaces a diagnostic emission, but no enrichment work runs and no
// matrix cells move.
//
// Composition. The daemon is a Sendable engine — not an actor —
// because its only mutable state is the high-water mark, and the
// daemon is run from inside the scheduler's per-estate actor.
// The scheduler already serialises every tick against one estate; adding an actor
// here would double-isolate without buying anything.
//
// Registration. A consumer wires the daemon into the scheduler by
// authoring a `SignalSpec` whose `emit` closure invokes
// `runOnce(...)` against the consumer-owned matrix tier and
// calibration registry, and yields a diagnostic emission so the
// signal report carries the daemon's heartbeat. The training daemon
// type itself does not couple to the scheduler API — see the
// scheduler-registration test in `TrainingDaemonTests` for the
// canonical wiring shape.
//
// Determinism. `runOnce` takes the matrices `inout` and the audit
// log by value; no `Date()` calls; the watermark is held inside the
// daemon. Two daemons fed the same inputs produce the same outputs.

import Foundation
import MootProductIdentity
import OSLog
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need SimHash, Hamming, OR-reduce, Fingerprint256 ops, HammingNN
// top-K, HLC, AuditGate, MatrixDecay, AuditLogFold, Bradley-Terry,
// NMF, FFT, eigenvalue centrality, or any other substrate primitive,
// it's already in SubstrateTypes / SubstrateKernel / SubstrateML.
// Specs: SUBSTRATETYPES_SPEC, SUBSTRATEKERNEL_SPEC and SUBSTRATEML_SPEC.
// Drift is caught by `make harness-validate-vectors`.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes

// MARK: - Tick report

/// One tick's outcome. The daemon's diagnostic emission carries a
/// summary derived from this report, and the test harness asserts
/// against it directly.
public struct TrainingDaemonTick: Sendable, Equatable, Codable {
    /// The gate's verdict at the start of the tick. Carries both the
    /// transition count and the configured threshold so callers can
    /// surface progress toward activation.
    public let decision: TrainingThresholdDecision

    /// What the enrichment pass did. `EnrichmentPassResult.empty`
    /// when the gate was closed.
    public let passResult: EnrichmentPassResult

    /// Captured for diagnostic logging — the watermark the daemon
    /// will use on the next tick. Equals `passResult.highWaterMark`
    /// when the gate was open; carries the prior watermark unchanged
    /// when it was closed.
    public let watermarkAfter: HLC

    public init(decision: TrainingThresholdDecision,
                passResult: EnrichmentPassResult,
                watermarkAfter: HLC) {
        self.decision = decision
        self.passResult = passResult
        self.watermarkAfter = watermarkAfter
    }
}

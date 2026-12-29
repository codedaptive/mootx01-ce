// TrainingDaemonReport.swift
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
import SubstrateTypes

// MARK: - Diagnostic report shape

/// Convenience for consumers building the daemon's per-tick
/// diagnostic emission. Keeps the title / detail format consistent
/// across estates so log scrapers can rely on a single shape.
public struct TrainingDaemonReport: Sendable, Equatable, Codable {
    public let estateUUID: UUID
    public let tick: TrainingDaemonTick

    public init(estateUUID: UUID, tick: TrainingDaemonTick) {
        self.estateUUID = estateUUID
        self.tick = tick
    }

    public var diagnosticTitle: String {
        tick.decision.isActive
            ? "training.daemon.active"
            : "training.daemon.dormant"
    }

    public var diagnosticDetail: String {
        "estate=\(estateUUID.uuidString.lowercased()) " +
        "transitions=\(tick.decision.transitionCount)/" +
        "\(tick.decision.threshold) " +
        "considered=\(tick.passResult.transitionsConsidered) " +
        "f=\(tick.passResult.fCellsTouched) " +
        "o=\(tick.passResult.oKeysTouched)"
    }
}

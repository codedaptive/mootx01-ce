// TrainingThresholdDecision+Codable.swift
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

/// Manual `Codable` for `TrainingThresholdDecision` so
/// `TrainingDaemonTick` is wholly Codable. Kept here (not on the gate
/// file) so the gate type stays minimal; the conformance gate only
/// needs the Codable shape from the tick report onward.
extension TrainingThresholdDecision: Codable {
    private enum CodingKeys: String, CodingKey {
        case state, transitionCount, threshold
    }

    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let state = try c.decode(String.self, forKey: .state)
        let n = try c.decode(Int.self, forKey: .transitionCount)
        let t = try c.decode(Int.self, forKey: .threshold)
        switch state {
        case "active":
            self = .active(transitionCount: n, threshold: t)
        default:
            self = .dormant(transitionCount: n, threshold: t)
        }
    }

    public func encode(to encoder: Encoder) throws {
        var c = encoder.container(keyedBy: CodingKeys.self)
        switch self {
        case .dormant(let n, let t):
            try c.encode("dormant", forKey: .state)
            try c.encode(n, forKey: .transitionCount)
            try c.encode(t, forKey: .threshold)
        case .active(let n, let t):
            try c.encode("active", forKey: .state)
            try c.encode(n, forKey: .transitionCount)
            try c.encode(t, forKey: .threshold)
        }
    }
}

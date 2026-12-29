import Foundation
import LocusKit

/// Snapshot of one signal's status. Returned in the array from
/// `signalStatus`. Equatable so tests can assert against expected
/// reports; Codable so the JSON shape can be checked by the conformance
/// harness.
public struct SignalReport: Sendable, Equatable, Codable {
    public let signalID: SignalID
    public let name: String
    public let triggerTag: String
    public let state: SignalState
    public let lastRunAt: Date?
    public let lastEmittedAt: Date?
    public let emissionCount: Int
    public let recentDiagnostics: [DiagnosticReport]
    public let recentOutcomes: [SignalRouteOutcome]
    public let concurrencyPolicy: ConcurrencyPolicy

    public init(
        signalID: SignalID,
        name: String,
        triggerTag: String,
        state: SignalState,
        lastRunAt: Date?,
        lastEmittedAt: Date?,
        emissionCount: Int,
        recentDiagnostics: [DiagnosticReport],
        recentOutcomes: [SignalRouteOutcome],
        concurrencyPolicy: ConcurrencyPolicy
    ) {
        self.signalID = signalID
        self.name = name
        self.triggerTag = triggerTag
        self.state = state
        self.lastRunAt = lastRunAt
        self.lastEmittedAt = lastEmittedAt
        self.emissionCount = emissionCount
        self.recentDiagnostics = recentDiagnostics
        self.recentOutcomes = recentOutcomes
        self.concurrencyPolicy = concurrencyPolicy
    }
}

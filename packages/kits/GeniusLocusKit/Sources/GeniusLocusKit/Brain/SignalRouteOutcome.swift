import Foundation
import LocusKit

/// Outcome of routing one `SignalEmission`. Recorded per emission in
/// `SignalReport.recentOutcomes` so the application can audit what
/// the scheduler did with each unit of work.
public enum SignalRouteOutcome: Sendable, Equatable, Codable {
    /// Routed through the named verb successfully — the verb is fully
    /// live in the estate and returned without error.
    case routed(verb: String)
    /// Verb call returned `notSupportedByEstate`. The route was
    /// attempted at the GLK boundary; the estate declined.
    case routedButVerbStubbed(verb: String)
    /// Diagnostic emission; surfaced through `signalStatus` instead
    /// of a verb call.
    case diagnosticRecorded
    /// Verb call failed for a reason other than the documented stub.
    case routeFailed(verb: String, reason: String)
}

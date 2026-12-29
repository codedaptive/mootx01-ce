import Foundation
import LocusKit

/// Operational state of a registered signal. Surfaced in
/// `SignalReport`. The values are stable strings on the Codable
/// boundary.
public enum SignalState: Sendable, Equatable, Codable {
    case idle
    case queued
    case running
    case lastRan
    case errored(reason: String)

    public var tag: String {
        switch self {
        case .idle: return "idle"
        case .queued: return "queued"
        case .running: return "running"
        case .lastRan: return "last_ran"
        case .errored: return "errored"
        }
    }
}

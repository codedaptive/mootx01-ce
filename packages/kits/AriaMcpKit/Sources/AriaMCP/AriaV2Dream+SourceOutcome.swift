import AriaMCPWire
import Foundation
import GeniusLocusKit
import NeuronKit

extension AriaV2Dream {
    /// These are source statuses, not service-invented lifecycle states.  The
    /// direct kit adapter currently returns only `.completed`; a resident or
    /// queue owner may return its observed active, already-running, or queued
    /// state without having it rewritten to completed.
    public enum SourceStatus: String, Sendable, Equatable {
        case completed
        case active
        case alreadyRunning = "already_running"
        case queued
    }

    public enum SourceOutcome: Sendable, Equatable {
        case completed(CycleReceipt)
        case active
        case alreadyRunning
        case queued

        var status: SourceStatus {
            switch self {
            case .completed: .completed
            case .active: .active
            case .alreadyRunning: .alreadyRunning
            case .queued: .queued
            }
        }

        var receipt: CycleReceipt? {
            guard case .completed(let receipt) = self else { return nil }
            return receipt
        }
    }

    /// Direct lower boundary.  Implementations receive a typed selected-estate
    /// admission and return lower status values; no legacy `ToolResult`, JSON,
    /// or rendered text crosses this boundary.
    public protocol Lower: Sendable {
        func run(_ admission: Admission, request: Request) async -> Result<SourceOutcome, Failure>
    }
}

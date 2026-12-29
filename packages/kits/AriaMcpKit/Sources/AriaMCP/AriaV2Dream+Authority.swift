import AriaMCPWire
import Foundation
import GeniusLocusKit
import NeuronKit

extension AriaV2Dream {
    public enum Failure: Error, Sendable, Equatable {
        case refusal(AriaV2OperationalRefusal)
        /// Caller-supplied argument was structurally valid but semantically out
        /// of range (e.g. `now` more than 24 hours in the future).  `Service`
        /// raises it as a -32602 error, so destructive paths are never reached
        /// with an out-of-range clock.
        case invalidArgument(String)
    }

    /// Selection and generation checks belong to the selected surface.  A
    /// refusal is an operation result; an invalidArgument is a thrown error,
    /// distinct from both malformed input (thrown by Request.init) and runtime
    /// unavailability (returned as a refusal envelope).
    public protocol Authority: Sendable {
        func admit(requestedEstateID: UUID?, requestedNow: Date?) async -> Result<Admission, Failure>
        func revalidate(_ admission: Admission) async -> Result<Void, Failure>
    }
}

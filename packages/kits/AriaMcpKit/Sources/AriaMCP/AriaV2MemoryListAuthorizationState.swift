// The live memory-list authorization state the selected surface supplies.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit

/// The selected surface supplies this authority. ARIA never fabricates an
/// authorization generation from process state or a grant snapshot.
public struct AriaV2MemoryListAuthorizationState: Sendable, Equatable {
    public let estateID: UUID
    public let callerID: String
    public let contextID: String
    public let policyVersion: String
    public let generation: String

    public init(estateID: UUID, callerID: String, contextID: String, policyVersion: String, generation: String) {
        self.estateID = estateID
        self.callerID = callerID
        self.contextID = contextID
        self.policyVersion = policyVersion
        self.generation = generation
    }
}

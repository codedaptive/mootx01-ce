import AriaMCPWire
import Foundation
import GeniusLocusKit
import NeuronKit

extension AriaV2Dream {
    /// The selected estate proof passed unchanged to the lower engine.
    public struct Admission: Sendable {
        public let estateID: UUID
        public let handle: EstateHandle
        public let callerBinding: String
        public let authorizationGeneration: String
        public let now: Date
        /// The dream session id for this one `moot_dream` call. Minted once at
        /// admission (`AriaV2Dream.mintSessionID()`) and passed unchanged to
        /// `DreamingDaemon.triggerDreamingCycle(now:sessionID:)`, which writes
        /// it into the cycle's start and end audit markers.
        public let sessionID: String

        public init(
            estateID: UUID,
            handle: EstateHandle,
            callerBinding: String,
            authorizationGeneration: String,
            now: Date,
            sessionID: String
        ) {
            self.estateID = estateID
            self.handle = handle
            self.callerBinding = callerBinding
            self.authorizationGeneration = authorizationGeneration
            self.now = now
            self.sessionID = sessionID
        }
    }
}

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

public struct AriaV2DrainStatusEntry: Sendable, Equatable {
    public let name: String
    public let state: String
    public let pending: Int
    /// Lane detail as the kit reports it (outcome counts, model, missing
    /// extractor). Omitted when the lane has none.
    public let detail: String?
    /// Rows the lane settled by rejecting them. Omitted for lanes without
    /// that outcome.
    public let rejected: Int?

    public init(name: String, state: String, pending: Int, detail: String? = nil, rejected: Int? = nil) {
        self.name = name
        self.state = state
        self.pending = pending
        self.detail = detail
        self.rejected = rejected
    }
}

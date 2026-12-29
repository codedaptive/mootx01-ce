import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

public struct AriaV2RebuildStatusData: Sendable, Equatable {
    public let state: String
    public let matrix: MatrixRefreshStatus?
    /// Last reported maintenance run, not a claim that its generations are still current.
    public let lastMaintenance: JSONValue?
    /// The running basis retrain's latest report; nil when no rebuild is running.
    public let progress: RebuildProgress?
    public init(state: String, matrix: MatrixRefreshStatus? = nil,
                lastMaintenance: JSONValue? = nil, progress: RebuildProgress? = nil) {
        self.state = state; self.matrix = matrix
        self.lastMaintenance = lastMaintenance; self.progress = progress
    }
}

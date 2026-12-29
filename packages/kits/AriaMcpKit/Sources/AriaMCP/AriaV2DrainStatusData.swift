import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

public struct AriaV2DrainStatusData: Sendable, Equatable {
    public let drains: [AriaV2DrainStatusEntry]
}

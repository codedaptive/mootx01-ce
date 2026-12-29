import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

public struct AriaV2EstateMapData: Sendable, Equatable {
    public let estateID: UUID
    public let wings: [AriaV2EstateMapWing]
}

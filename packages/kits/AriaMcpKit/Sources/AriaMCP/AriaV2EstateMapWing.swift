import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

public struct AriaV2EstateMapWing: Sendable, Equatable {
    public let name: String
    public let rooms: [AriaV2EstateMapRoom]
}

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

public struct AriaV2TimingReportData: Sendable, Equatable {
    public let sinceMilliseconds: Int64
    public let watermarkMilliseconds: Int64
    public let truncated: Bool
}

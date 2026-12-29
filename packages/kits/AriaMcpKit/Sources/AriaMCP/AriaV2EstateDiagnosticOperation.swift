import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

public enum AriaV2EstateDiagnosticOperation: String, Sendable, Equatable {
    case estatePing = "moot_estate_ping"
    case estateStatus = "moot_estate_status"
    case estateMap = "moot_estate_map"
    case drainStatus = "moot_drain_status"
    case rebuildStatus = "moot_rebuild_status"
    case timingReport = "moot_timing_report"
}

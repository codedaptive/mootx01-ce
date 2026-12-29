import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

public enum AriaV2EstatePingResult: Sendable, Equatable {
    case mounted(AriaV2EstatePingData)
    case refusal(AriaV2OperationalRefusal)
}

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

public struct AriaV2AllowEstateDiagnosticsAccess: AriaV2EstateDiagnosticsAccessGate {
    public init() {}

    public func admit(
        _ operation: AriaV2EstateDiagnosticOperation,
        context: AriaV2EstateDiagnosticsContext
    ) async -> AriaV2OperationalRefusal? {
        _ = operation
        _ = context
        return nil
    }
}

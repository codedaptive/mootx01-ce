import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import SubstrateTypes

/// Admission remains outside data collection.  A host can bind this to the
/// selected caller/session policy without exposing a legacy text runner.
public protocol AriaV2EstateDiagnosticsAccessGate: Sendable {
    func admit(
        _ operation: AriaV2EstateDiagnosticOperation,
        context: AriaV2EstateDiagnosticsContext
    ) async -> AriaV2OperationalRefusal?
}

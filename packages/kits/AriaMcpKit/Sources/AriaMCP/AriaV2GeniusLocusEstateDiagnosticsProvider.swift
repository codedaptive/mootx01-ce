import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

/// Direct adapter for the public GeniusLocusKit and NeuronKit read APIs.
/// It deliberately does not call `ToolDispatcher` or inspect rendered text.
public struct AriaV2GeniusLocusEstateDiagnosticsProvider: AriaV2EstateDiagnosticsProvider {
    public static let timingWindowMaxEvents = 262_144

    let kit: GeniusLocusKit
    let handle: EstateHandle

    public init(kit: GeniusLocusKit, handle: EstateHandle) {
        self.kit = kit
        self.handle = handle
    }

    func validate(_ context: AriaV2EstateDiagnosticsContext) throws {
        guard context.estateID == handle.estateUUID else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "The selected estate is not available to this diagnostics provider.")
        }
    }
}

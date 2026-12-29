import AriaMCPWire
import Foundation
import GeniusLocusKit
import LatticeLib
import LocusKit
import ModelRuntimeKit
import NeuronKit
import ServingLib
import SubstrateTypes

/// The shared request shape for the diagnostic tools.  These tools
/// accept only an optional selected-estate UUID; timing windows are owned by
/// the provider, not silently inherited from the legacy `since_ms` runner.
public struct AriaV2EstateDiagnosticsRequest: Sendable, Equatable {
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["estate_id"])
        estateID = try decoder.optionalUUID("estate_id")
    }
}

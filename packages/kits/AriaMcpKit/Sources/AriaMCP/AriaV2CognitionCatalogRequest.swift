import AriaMCPWire
import CognitionKit
import Foundation
import GeniusLocusKit
import ServingLib

/// Shared typed request for the two selected-v2 cognition directories.
/// `verbose` gates a terse/verbose split: terse (default) returns the
/// minimal name+description row; verbose returns the full schema row.
public struct AriaV2CognitionCatalogRequest: Sendable, Equatable {
    public let verbose: Bool
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(
            arguments, allowedKeys: ["verbose", "estate_id"])
        verbose = try decoder.optionalBoolean("verbose") ?? false
        estateID = try decoder.optionalUUID("estate_id")
    }
}

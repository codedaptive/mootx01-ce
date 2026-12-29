import AriaMCPWire
import ServingLib

/// The exact three-field record attached to every stable provider call.
public struct FirstPartyProviderCompatibility: Sendable, Equatable {
    public let contractVersion: String
    public let ariaSupportedVersion: String
    public let capabilityDigest: String

    public init(
        contractVersion: String,
        ariaSupportedVersion: String,
        capabilityDigest: String
    ) {
        self.contractVersion = contractVersion
        self.ariaSupportedVersion = ariaSupportedVersion
        self.capabilityDigest = capabilityDigest
    }

    public var jsonValue: JSONValue {
        .object([
            "contract_version": .string(contractVersion),
            "aria_supported_version": .string(ariaSupportedVersion),
            "capability_digest": .string(capabilityDigest),
        ])
    }
}

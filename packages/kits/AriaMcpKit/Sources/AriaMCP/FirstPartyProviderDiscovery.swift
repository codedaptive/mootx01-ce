// FirstPartyProviderDiscovery.swift
import AriaMCPWire
import ServingLib

/// The stable discovery record returned beside the existing MCP initialization
/// and `tools/list` exchanges.  It adds first-party contract identity without
/// changing either JSON-RPC envelope.
public struct FirstPartyProviderDiscovery: Sendable, Equatable {
    public let providerName: String
    public let contractVersion: String
    public let ariaSupportedVersion: String
    public let capabilities: [String]
    public let capabilityDigest: String

    public init(
        providerName: String,
        contractVersion: String,
        ariaSupportedVersion: String,
        capabilities: [String],
        capabilityDigest: String
    ) {
        self.providerName = providerName
        self.contractVersion = contractVersion
        self.ariaSupportedVersion = ariaSupportedVersion
        self.capabilities = capabilities
        self.capabilityDigest = capabilityDigest
    }

    public var jsonValue: JSONValue {
        .object([
            "provider": .string(providerName),
            "contract_version": .string(contractVersion),
            "aria_supported_version": .string(ariaSupportedVersion),
            "capabilities": .array(capabilities.map(JSONValue.string)),
            "capability_digest": .string(capabilityDigest),
        ])
    }
}

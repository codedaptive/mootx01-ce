import Foundation

public struct FirstPartyDescriptor: Sendable, Equatable {

    public var schemaVersion: Int
    public var providerIdentifier: String
    public var serviceIdentifier: String
    public var endpoint: String
    public var authProtocol: String
    public var authKeyIdentifier: String
    public var publishedAt: UInt64
    public var instanceIdentifier: UUID
    public var estateIdentifier: UUID
    public var binaryVersion: String
    public var contractRevision: Int
    public var mcpProtocolVersion: String
    public var capabilities: [String]
    public var credentialGeneration: UInt64
    public var descriptorGeneration: UInt64
    public var descriptorMAC: [UInt8]

    public init(
        schemaVersion: Int,
        providerIdentifier: String,
        serviceIdentifier: String,
        endpoint: String,
        authProtocol: String,
        authKeyIdentifier: String,
        publishedAt: UInt64,
        instanceIdentifier: UUID,
        estateIdentifier: UUID,
        binaryVersion: String,
        contractRevision: Int,
        mcpProtocolVersion: String,
        capabilities: [String],
        credentialGeneration: UInt64,
        descriptorGeneration: UInt64,
        descriptorMAC: [UInt8]
    ) {
        self.schemaVersion = schemaVersion
        self.providerIdentifier = providerIdentifier
        self.serviceIdentifier = serviceIdentifier
        self.endpoint = endpoint
        self.authProtocol = authProtocol
        self.authKeyIdentifier = authKeyIdentifier
        self.publishedAt = publishedAt
        self.instanceIdentifier = instanceIdentifier
        self.estateIdentifier = estateIdentifier
        self.binaryVersion = binaryVersion
        self.contractRevision = contractRevision
        self.mcpProtocolVersion = mcpProtocolVersion
        self.capabilities = capabilities
        self.credentialGeneration = credentialGeneration
        self.descriptorGeneration = descriptorGeneration
        self.descriptorMAC = descriptorMAC
    }
}

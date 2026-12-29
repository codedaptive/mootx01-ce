// FirstPartyServerIdentity.swift
import AriaMCPWire
import Foundation
import ServingLib

/// What the first-party lane's `initialize` must report, and what the client
/// checks it against.
///
/// Every field is drawn from the ACTIVE, MAC-VERIFIED descriptor, so a truthful
/// `serverInfo` and a verified descriptor cannot disagree — if they did, the
/// client would have no way to tell which was lying.
public struct FirstPartyServerIdentity: Sendable, Equatable {
    public let name: String
    public let binaryVersion: String
    public let instanceIdentifier: UUID
    public let estateIdentifier: UUID
    public let descriptorGeneration: UInt64
    public let credentialGeneration: UInt64
    public let contractRevision: Int
    public let mcpProtocolVersion: String

    public init(
        name: String,
        binaryVersion: String,
        instanceIdentifier: UUID,
        estateIdentifier: UUID,
        descriptorGeneration: UInt64,
        credentialGeneration: UInt64,
        contractRevision: Int,
        mcpProtocolVersion: String
    ) {
        self.name = name
        self.binaryVersion = binaryVersion
        self.instanceIdentifier = instanceIdentifier
        self.estateIdentifier = estateIdentifier
        self.descriptorGeneration = descriptorGeneration
        self.credentialGeneration = credentialGeneration
        self.contractRevision = contractRevision
        self.mcpProtocolVersion = mcpProtocolVersion
    }

    /// Build the identity from a descriptor the caller has already verified.
    public init(verifiedDescriptor descriptor: FirstPartyDescriptor, serverName: String) {
        self.init(
            name: serverName,
            binaryVersion: descriptor.binaryVersion,
            instanceIdentifier: descriptor.instanceIdentifier,
            estateIdentifier: descriptor.estateIdentifier,
            descriptorGeneration: descriptor.descriptorGeneration,
            credentialGeneration: descriptor.credentialGeneration,
            contractRevision: descriptor.contractRevision,
            mcpProtocolVersion: descriptor.mcpProtocolVersion
        )
    }
}

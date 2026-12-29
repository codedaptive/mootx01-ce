import Foundation

extension FirstPartyAuthProtocol {

    public static func sessionTranscript(
        descriptorDigest: [UInt8],
        providerIdentifier: String,
        serviceIdentifier: String,
        endpoint: String,
        instanceIdentifier: UUID,
        estateIdentifier: UUID,
        binaryVersion: String,
        descriptorSchemaVersion: Int,
        contractRevision: Int,
        mcpProtocolVersion: String,
        credentialGeneration: UInt64,
        descriptorGeneration: UInt64,
        clientNonce: [UInt8],
        serverNonce: [UInt8],
        sessionIdentifier: [UInt8],
        issuedAt: UInt64,
        idleExpiry: UInt64,
        absoluteExpiry: UInt64,
        profile: ServingProfile
    ) -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendString(profile.sessionDomain)
        encoder.appendBytes(descriptorDigest)
        encoder.appendString(providerIdentifier)
        encoder.appendString(serviceIdentifier)
        encoder.appendString(endpoint)
        encoder.appendUUID(instanceIdentifier)
        encoder.appendUUID(estateIdentifier)
        encoder.appendString(binaryVersion)
        encoder.appendUInt64(UInt64(bitPattern: Int64(descriptorSchemaVersion)))
        encoder.appendUInt64(UInt64(bitPattern: Int64(contractRevision)))
        encoder.appendString(mcpProtocolVersion)
        encoder.appendUInt64(credentialGeneration)
        encoder.appendUInt64(descriptorGeneration)
        encoder.appendBytes(clientNonce)
        encoder.appendBytes(serverNonce)
        encoder.appendBytes(sessionIdentifier)
        encoder.appendUInt64(issuedAt)
        encoder.appendUInt64(idleExpiry)
        encoder.appendUInt64(absoluteExpiry)
        return encoder.bytes
    }
}

import Foundation
import SubstrateKernel

extension FirstPartyDescriptor {

    public func macInput(profile: ServingProfile) -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendString(profile.descriptorDomain)
        encoder.appendUInt64(UInt64(bitPattern: Int64(schemaVersion)))
        encoder.appendString(providerIdentifier)
        encoder.appendString(serviceIdentifier)
        encoder.appendString(endpoint)
        encoder.appendString(authProtocol)
        encoder.appendString(authKeyIdentifier)
        encoder.appendUInt64(publishedAt)
        encoder.appendUUID(instanceIdentifier)
        encoder.appendUUID(estateIdentifier)
        encoder.appendString(binaryVersion)
        encoder.appendUInt64(UInt64(bitPattern: Int64(contractRevision)))
        encoder.appendString(mcpProtocolVersion)
        encoder.appendCapabilities(capabilities)
        encoder.appendUInt64(credentialGeneration)
        encoder.appendUInt64(descriptorGeneration)
        return encoder.bytes
    }

    public func canonicalBytes(profile: ServingProfile) -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendBytes(macInput(profile: profile))
        encoder.appendBytes(descriptorMAC)
        return encoder.bytes
    }

    public func digest(profile: ServingProfile) -> [UInt8] {
        SHA256.hash(canonicalBytes(profile: profile))
    }

    public var hasEncodableFieldWidths: Bool {
        schemaVersion >= 0
            && contractRevision >= 0
            && descriptorMAC.count <= Int(UInt32.max)
            && capabilities.count <= Int(UInt32.max)
    }

    public func verifyMAC(installationRoot: [UInt8], profile: ServingProfile) -> Bool {
        guard hasEncodableFieldWidths else { return false }
        guard descriptorMAC.count == FirstPartyAuthProtocol.macByteCount else { return false }
        let expected = GrantHKDF.hmac(
            key: FirstPartyAuthProtocol.descriptorKey(installationRoot: installationRoot, profile: profile),
            data: macInput(profile: profile)
        )
        return FirstPartyAuthProtocol.constantTimeEquals(expected, descriptorMAC)
    }
}

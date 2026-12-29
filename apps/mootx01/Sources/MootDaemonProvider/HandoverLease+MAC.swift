import Foundation
import AriaMCP
import ServingLib
import SubstrateKernel

extension HandoverLease {

    /// The canonical MAC input: the lease domain and every field except the
    /// MAC itself, in fixed order via `CanonicalEncoder` (length-prefixed —
    /// the same anti-ambiguity argument as every other provider MAC input; a
    /// signing identity is itself three length-prefixed strings, so no two
    /// identities can collide by concatenation).
    public func macInput() -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendString(Self.leaseDomain)
        encoder.appendUUID(leaseIdentifier)
        encoder.appendUUID(estateIdentifier)
        encoder.appendUInt64(estateSchemaVersion)
        encoder.appendUUID(sourceInstance)
        encoder.appendUUID(targetInstance)
        Self.appendIdentity(sourceIdentity, to: &encoder)
        Self.appendIdentity(targetIdentity, to: &encoder)
        encoder.appendUInt64(credentialGeneration)
        encoder.appendUInt64(providerGeneration)
        encoder.appendUInt64(descriptorGeneration)
        encoder.appendUInt64(issuedAt)
        encoder.appendUInt64(expiresAt)
        encoder.appendBytes(nonce)
        return encoder.bytes
    }

    private static func appendIdentity(
        _ identity: SigningIdentityDescriptor, to encoder: inout CanonicalEncoder
    ) {
        encoder.appendString(identity.teamIdentifier)
        encoder.appendString(identity.bundleIdentifier)
        encoder.appendString(identity.signingClass.rawValue)
    }

    public func sealed(installationRoot: [UInt8]) -> HandoverLease {
        var copy = self
        copy.leaseMAC = GrantHKDF.hmac(
            key: Self.leaseKey(installationRoot: installationRoot),
            data: macInput()
        )
        return copy
    }

    public func verifyMAC(installationRoot: [UInt8]) -> Bool {
        guard leaseMAC.count == FirstPartyAuthProtocol.macByteCount else { return false }
        let expected = GrantHKDF.hmac(
            key: Self.leaseKey(installationRoot: installationRoot),
            data: macInput()
        )
        return FirstPartyAuthProtocol.constantTimeEquals(expected, leaseMAC)
    }
}

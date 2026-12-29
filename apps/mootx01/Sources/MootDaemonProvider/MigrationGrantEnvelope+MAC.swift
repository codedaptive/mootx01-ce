import Foundation
import AriaMCP
import ServingLib
import SubstrateKernel

extension MigrationGrantEnvelope {

    public static func grantKey(installationRoot: [UInt8], challenge: MigrationChallenge) -> [UInt8] {
        GrantHKDF.deriveKey(
            inputKeyMaterial: installationRoot,
            salt: challenge.challengeDigest(),
            info: Array(grantDomain.utf8),
            outputByteCount: FirstPartyAuthProtocol.macByteCount
        )
    }

    /// The canonical MAC input: the domain and every field except the MAC and
    /// the raw bookmark BYTES — the bookmark participates through its digest,
    /// so verification never requires holding the bytes and the bytes cannot
    /// be swapped under a valid MAC.
    public func macInput() -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendString(Self.grantDomain)
        encoder.appendUUID(grantIdentifier)
        encoder.appendUUID(providerInstance)
        encoder.appendString(candidateClass.rawValue)
        encoder.appendUUID(challengeIdentifier)
        encoder.appendUInt64(credentialGeneration)
        encoder.appendUInt64(providerGeneration)
        encoder.appendUInt64(descriptorGeneration)
        encoder.appendUInt64(issuedAt)
        encoder.appendUInt64(expiresAt)
        encoder.appendBytes(bookmarkDigestSHA256)
        encoder.appendString(escrowMarker.rawValue)
        return encoder.bytes
    }

    public func sealed(installationRoot: [UInt8], challenge: MigrationChallenge) -> MigrationGrantEnvelope {
        var copy = self
        copy.grantMAC = GrantHKDF.hmac(
            key: Self.grantKey(installationRoot: installationRoot, challenge: challenge),
            data: macInput()
        )
        return copy
    }

    public func verifyMAC(installationRoot: [UInt8], challenge: MigrationChallenge) -> Bool {
        guard grantMAC.count == FirstPartyAuthProtocol.macByteCount else { return false }
        let expected = GrantHKDF.hmac(
            key: Self.grantKey(installationRoot: installationRoot, challenge: challenge),
            data: macInput()
        )
        return FirstPartyAuthProtocol.constantTimeEquals(expected, grantMAC)
    }
}

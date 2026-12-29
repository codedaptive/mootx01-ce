import Foundation
import AriaMCP
import ServingLib
import SubstrateKernel

extension MigrationReceipt {

    public static func receiptKey(installationRoot: [UInt8]) -> [UInt8] {
        GrantHKDF.deriveKey(
            inputKeyMaterial: installationRoot,
            salt: [UInt8](repeating: 0, count: 32),
            info: Array(receiptDomain.utf8),
            outputByteCount: FirstPartyAuthProtocol.macByteCount
        )
    }

    /// The canonical MAC input: domain and every field except the MAC.
    /// `staleAccepted` participates as 0/1 — flipping the flag without
    /// resealing fails verification.
    public func macInput() -> [UInt8] {
        var encoder = CanonicalEncoder()
        encoder.appendString(Self.receiptDomain)
        encoder.appendUUID(transactionIdentifier)
        encoder.appendString(state.rawValue)
        encoder.appendString(sourceClass.rawValue)
        encoder.appendString(sourceDigestHex)
        encoder.appendString(destinationDigestHex)
        encoder.appendUUID(estateIdentifier)
        encoder.appendUInt64(schemaVersion)
        encoder.appendString(keyTransition.rawValue)
        encoder.appendUInt64(credentialGeneration)
        encoder.appendUInt64(providerGeneration)
        encoder.appendUInt64(descriptorGeneration)
        encoder.appendString(grantDigestHex)
        encoder.appendString(backupDigestHex)
        encoder.appendUInt64(staleAccepted ? 1 : 0)
        encoder.appendUInt64(stagedAt)
        encoder.appendUInt64(finalizedAt)
        return encoder.bytes
    }

    public func sealed(installationRoot: [UInt8]) -> MigrationReceipt {
        var copy = self
        copy.receiptMAC = GrantHKDF.hmac(
            key: Self.receiptKey(installationRoot: installationRoot),
            data: macInput()
        )
        return copy
    }

    public func verifyMAC(installationRoot: [UInt8]) -> Bool {
        guard receiptMAC.count == FirstPartyAuthProtocol.macByteCount else { return false }
        let expected = GrantHKDF.hmac(
            key: Self.receiptKey(installationRoot: installationRoot),
            data: macInput()
        )
        return FirstPartyAuthProtocol.constantTimeEquals(expected, receiptMAC)
    }

}

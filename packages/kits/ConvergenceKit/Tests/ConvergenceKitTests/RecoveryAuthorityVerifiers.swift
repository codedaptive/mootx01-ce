// Shared test setup for the SecretSyncRecoveryAuthorityContractTests files and FullLossFixture: the digester and verifiers they inject.
import Foundation

@testable import ConvergenceKit

struct RecoveryAuthorityDigester: SecretSyncDigesting {
    func digest(canonicalBytes: Data) throws -> SecretRecordDigest {
        var bytes = [UInt8](repeating: 0, count: SecretRecordDigest.byteCount)
        for (index, byte) in canonicalBytes.enumerated() {
            let slot = index % bytes.count
            bytes[slot] = bytes[slot] &+ byte &+ UInt8(truncatingIfNeeded: index)
        }
        return try SecretRecordDigest(bytes: Data(bytes))
    }
}

struct ReplacementSignatureVerifier: SecretSignatureVerifying {
    func verify(
        signature: Data,
        canonicalBytes: Data,
        signingPublicKey: SigningPublicKeyDescriptor
    ) throws -> Bool {
        (signature == Data([0x71]) || signature == Data([0x75]))
            && !canonicalBytes.isEmpty
            && signingPublicKey.keyIdentifier == Data([0x57])
    }
}

struct RecoveryAuthorityVerifier: FullLossRecoveryProofVerifying {
    let expectedAuthorizationKey: SigningPublicKeyDescriptor
    let expectedSigningKey: SigningPublicKeyDescriptor
    let expectedAgreementKey: KeyAgreementPublicKeyDescriptor
    let acceptSigningPossession: Bool
    let acceptAgreementPossession: Bool

    func verifyRecoveryAuthorization(
        signature: Data,
        canonicalBytes: Data,
        signingPublicKey: SigningPublicKeyDescriptor
    ) throws -> Bool {
        signature == Data([0x54])
            && !canonicalBytes.isEmpty
            && signingPublicKey == expectedAuthorizationKey
    }

    func verifyReplacementSigningPossession(
        proof: Data,
        canonicalBytes: Data,
        signingPublicKey: SigningPublicKeyDescriptor
    ) throws -> Bool {
        acceptSigningPossession
            && proof == Data([0x52])
            && !canonicalBytes.isEmpty
            && signingPublicKey == expectedSigningKey
    }

    func verifyReplacementAgreementPossession(
        proof: Data,
        canonicalBytes: Data,
        agreementPublicKey: KeyAgreementPublicKeyDescriptor
    ) throws -> Bool {
        acceptAgreementPossession
            && proof == Data([0x53])
            && !canonicalBytes.isEmpty
            && agreementPublicKey == expectedAgreementKey
    }
}

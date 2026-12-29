import Foundation

/// Role-separated transcript proved by the fresh replacement private keys.
public struct FullLossRecoveryPossessionChallenge:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let role: FullLossRecoveryPossessionRole
    public let challenge: FullLossRecoveryChallenge
    public let scopeID: SecretScopeID
    public let currentCommitDigest: SecretRecordDigest
    public let candidateEpoch: UInt64
    public let replacementDeviceID: TrustedDeviceID
    public let replacementCredentialID: DeviceCredentialID
    public let signingPublicKey: SigningPublicKeyDescriptor
    public let agreementPublicKey: KeyAgreementPublicKeyDescriptor

    public init(
        role: FullLossRecoveryPossessionRole,
        challenge: FullLossRecoveryChallenge,
        scopeID: SecretScopeID,
        currentCommitDigest: SecretRecordDigest,
        candidateEpoch: UInt64,
        replacementDeviceID: TrustedDeviceID,
        replacementCredentialID: DeviceCredentialID,
        signingPublicKey: SigningPublicKeyDescriptor,
        agreementPublicKey: KeyAgreementPublicKeyDescriptor
    ) throws {
        guard
            candidateEpoch > 0,
            signingPublicKey.keyIdentifier != agreementPublicKey.keyIdentifier,
            signingPublicKey.publicKeyBytes != agreementPublicKey.publicKeyBytes
        else {
            throw FullLossRecoveryContractError.invalidPossessionTranscript
        }
        self.role = role
        self.challenge = challenge
        self.scopeID = scopeID
        self.currentCommitDigest = currentCommitDigest
        self.candidateEpoch = candidateEpoch
        self.replacementDeviceID = replacementDeviceID
        self.replacementCredentialID = replacementCredentialID
        self.signingPublicKey = signingPublicKey
        self.agreementPublicKey = agreementPublicKey
    }

    public var canonicalDomain: SecretSyncCanonicalDomain {
        .fullLossRecoveryPossessionChallenge
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        [
            .init(tag: 1, value: SecretSyncCanonicalValue.string(role.rawValue)),
            .init(tag: 2, value: SecretSyncCanonicalValue.uuid(challenge.requestID)),
            .init(tag: 3, value: SecretSyncCanonicalValue.uuid(challenge.challengeID)),
            .init(tag: 4, value: SecretSyncCanonicalValue.uuid(challenge.sessionID)),
            .init(tag: 5, value: challenge.nonce),
            .init(tag: 6, value: SecretSyncCanonicalValue.uint64(challenge.issuedAtMilliseconds)),
            .init(tag: 7, value: SecretSyncCanonicalValue.uint64(challenge.expiresAtMilliseconds)),
            .init(tag: 8, value: SecretSyncCanonicalValue.uuid(scopeID.rawValue)),
            .init(tag: 9, value: currentCommitDigest.bytes),
            .init(tag: 10, value: SecretSyncCanonicalValue.uint64(candidateEpoch)),
            .init(tag: 11, value: SecretSyncCanonicalValue.uuid(replacementDeviceID.rawValue)),
            .init(tag: 12, value: SecretSyncCanonicalValue.uuid(replacementCredentialID.rawValue)),
            .init(tag: 13, value: try recoverySigningDescriptor(signingPublicKey)),
            .init(tag: 14, value: try recoveryAgreementDescriptor(agreementPublicKey)),
        ]
    }

    private enum CodingKeys: String, CodingKey {
        case role, challenge, scopeID, currentCommitDigest, candidateEpoch
        case replacementDeviceID, replacementCredentialID
        case signingPublicKey, agreementPublicKey
    }

    public init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            role: values.decode(
                FullLossRecoveryPossessionRole.self,
                forKey: .role
            ),
            challenge: values.decode(
                FullLossRecoveryChallenge.self,
                forKey: .challenge
            ),
            scopeID: values.decode(SecretScopeID.self, forKey: .scopeID),
            currentCommitDigest: values.decode(
                SecretRecordDigest.self,
                forKey: .currentCommitDigest
            ),
            candidateEpoch: values.decode(UInt64.self, forKey: .candidateEpoch),
            replacementDeviceID: values.decode(
                TrustedDeviceID.self,
                forKey: .replacementDeviceID
            ),
            replacementCredentialID: values.decode(
                DeviceCredentialID.self,
                forKey: .replacementCredentialID
            ),
            signingPublicKey: values.decode(
                SigningPublicKeyDescriptor.self,
                forKey: .signingPublicKey
            ),
            agreementPublicKey: values.decode(
                KeyAgreementPublicKeyDescriptor.self,
                forKey: .agreementPublicKey
            )
        )
    }
}

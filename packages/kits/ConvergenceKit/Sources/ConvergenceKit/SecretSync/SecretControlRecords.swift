import Foundation

/// Complete immutable record set that must validate as a unit before commit.
public struct SecretControlRecords:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let state: SecretTransitionState
    public let signedPolicy: SignedSecretPolicyEpoch
    public let sealedPayload: SealedPayload
    public let recipientEnvelopes: [RecipientKeyEnvelope]
    public let recoveryEnvelope: RecoveryEnvelope?
    public let purgeRequirements: [PurgeRequirement]
    public let purgeReceipts: [SignedPurgeReceipt]
    public let recoveryAuthorization: FullLossRecoveryAuthorization?

    public init(
        state: SecretTransitionState,
        signedPolicy: SignedSecretPolicyEpoch,
        sealedPayload: SealedPayload,
        recipientEnvelopes: [RecipientKeyEnvelope],
        recoveryEnvelope: RecoveryEnvelope?,
        purgeRequirements: [PurgeRequirement],
        purgeReceipts: [SignedPurgeReceipt],
        recoveryAuthorization: FullLossRecoveryAuthorization?
    ) throws {
        self.state = state
        self.signedPolicy = signedPolicy
        self.sealedPayload = sealedPayload
        self.recipientEnvelopes = try sortedUniqueRecords(
            recipientEnvelopes,
            digest: \.recordDigest,
            field: "recipientEnvelopes"
        )
        self.recoveryEnvelope = recoveryEnvelope
        self.purgeRequirements = try sortedUniqueRecords(
            purgeRequirements,
            digest: \.recordDigest,
            field: "purgeRequirements",
            allowEmpty: true
        )
        self.purgeReceipts = try sortedUniqueRecords(
            purgeReceipts,
            digest: \.recordDigest,
            field: "purgeReceipts",
            allowEmpty: true
        )
        self.recoveryAuthorization = recoveryAuthorization
    }

    private enum CodingKeys: String, CodingKey {
        case state
        case signedPolicy
        case sealedPayload
        case recipientEnvelopes
        case recoveryEnvelope
        case purgeRequirements
        case purgeReceipts
        case recoveryAuthorization
    }

    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            state: container.decode(SecretTransitionState.self, forKey: .state),
            signedPolicy: container.decode(
                SignedSecretPolicyEpoch.self,
                forKey: .signedPolicy
            ),
            sealedPayload: container.decode(
                SealedPayload.self,
                forKey: .sealedPayload
            ),
            recipientEnvelopes: container.decode(
                [RecipientKeyEnvelope].self,
                forKey: .recipientEnvelopes
            ),
            recoveryEnvelope: container.decodeIfPresent(
                RecoveryEnvelope.self,
                forKey: .recoveryEnvelope
            ),
            purgeRequirements: container.decode(
                [PurgeRequirement].self,
                forKey: .purgeRequirements
            ),
            purgeReceipts: container.decode(
                [SignedPurgeReceipt].self,
                forKey: .purgeReceipts
            ),
            recoveryAuthorization: container.decodeIfPresent(
                FullLossRecoveryAuthorization.self,
                forKey: .recoveryAuthorization
            )
        )
    }

    func committedCopy() throws -> SecretControlRecords {
        try SecretControlRecords(
            state: .committed,
            signedPolicy: signedPolicy,
            sealedPayload: sealedPayload,
            recipientEnvelopes: recipientEnvelopes,
            recoveryEnvelope: recoveryEnvelope,
            purgeRequirements: purgeRequirements,
            purgeReceipts: purgeReceipts,
            recoveryAuthorization: recoveryAuthorization
        )
    }
}

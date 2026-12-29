import Foundation

/// Exact digest set authenticated by the recovery authorization proof.
///
/// The candidate commit is intentionally absent to prevent a proof/commit
/// digest cycle. The commit instead references the finished proof digest.
public struct FullLossRecoveryCandidateSemantics:
    Sendable,
    Codable,
    Hashable,
    SecretSyncCanonicalEncodable
{
    public let scopeSnapshotDigest: SecretRecordDigest
    public let signedPolicyDigest: SecretRecordDigest
    public let sealedPayloadDigest: SecretRecordDigest
    public let recipientEnvelopeDigests: [SecretRecordDigest]
    public let recoveryEnvelopeDigest: SecretRecordDigest
    public let purgeRequirementDigests: [SecretRecordDigest]
    public let purgeReceiptDigests: [SecretRecordDigest]
    public let credentialDigests: [SecretRecordDigest]
    public let trustRecordDigests: [SecretRecordDigest]

    public init(
        scopeSnapshotDigest: SecretRecordDigest,
        signedPolicyDigest: SecretRecordDigest,
        sealedPayloadDigest: SecretRecordDigest,
        recipientEnvelopeDigests: [SecretRecordDigest],
        recoveryEnvelopeDigest: SecretRecordDigest,
        purgeRequirementDigests: [SecretRecordDigest],
        purgeReceiptDigests: [SecretRecordDigest],
        credentialDigests: [SecretRecordDigest],
        trustRecordDigests: [SecretRecordDigest]
    ) throws {
        self.scopeSnapshotDigest = scopeSnapshotDigest
        self.signedPolicyDigest = signedPolicyDigest
        self.sealedPayloadDigest = sealedPayloadDigest
        self.recipientEnvelopeDigests = try recoverySortedDigests(
            recipientEnvelopeDigests,
            allowEmpty: false
        )
        self.recoveryEnvelopeDigest = recoveryEnvelopeDigest
        self.purgeRequirementDigests = try recoverySortedDigests(
            purgeRequirementDigests,
            allowEmpty: true
        )
        self.purgeReceiptDigests = try recoverySortedDigests(
            purgeReceiptDigests,
            allowEmpty: true
        )
        self.credentialDigests = try recoverySortedDigests(
            credentialDigests,
            allowEmpty: false
        )
        self.trustRecordDigests = try recoverySortedDigests(
            trustRecordDigests,
            allowEmpty: false
        )
    }

    private enum CodingKeys: String, CodingKey {
        case scopeSnapshotDigest, signedPolicyDigest, sealedPayloadDigest
        case recipientEnvelopeDigests, recoveryEnvelopeDigest
        case purgeRequirementDigests, purgeReceiptDigests
        case credentialDigests, trustRecordDigests
    }

    public init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        try self.init(
            scopeSnapshotDigest: values.decode(
                SecretRecordDigest.self,
                forKey: .scopeSnapshotDigest
            ),
            signedPolicyDigest: values.decode(
                SecretRecordDigest.self,
                forKey: .signedPolicyDigest
            ),
            sealedPayloadDigest: values.decode(
                SecretRecordDigest.self,
                forKey: .sealedPayloadDigest
            ),
            recipientEnvelopeDigests: values.decode(
                [SecretRecordDigest].self,
                forKey: .recipientEnvelopeDigests
            ),
            recoveryEnvelopeDigest: values.decode(
                SecretRecordDigest.self,
                forKey: .recoveryEnvelopeDigest
            ),
            purgeRequirementDigests: values.decode(
                [SecretRecordDigest].self,
                forKey: .purgeRequirementDigests
            ),
            purgeReceiptDigests: values.decode(
                [SecretRecordDigest].self,
                forKey: .purgeReceiptDigests
            ),
            credentialDigests: values.decode(
                [SecretRecordDigest].self,
                forKey: .credentialDigests
            ),
            trustRecordDigests: values.decode(
                [SecretRecordDigest].self,
                forKey: .trustRecordDigests
            )
        )
    }
}

private func recoverySortedDigests(
    _ values: [SecretRecordDigest],
    allowEmpty: Bool
) throws -> [SecretRecordDigest] {
    if values.isEmpty, !allowEmpty {
        throw FullLossRecoveryContractError.emptyDigestSet
    }
    let sorted = values.sorted { $0.bytes.lexicographicallyPrecedes($1.bytes) }
    for index in sorted.indices.dropFirst() where sorted[index] == sorted[index - 1] {
        throw FullLossRecoveryContractError.duplicateDigest
    }
    return sorted
}

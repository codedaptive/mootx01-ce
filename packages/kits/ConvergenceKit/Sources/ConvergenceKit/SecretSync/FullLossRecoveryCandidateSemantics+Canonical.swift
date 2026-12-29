import Foundation

extension FullLossRecoveryCandidateSemantics {
    public var canonicalDomain: SecretSyncCanonicalDomain {
        .fullLossRecoveryCandidateSemantics
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        [
            .init(tag: 1, value: scopeSnapshotDigest.bytes),
            .init(tag: 2, value: signedPolicyDigest.bytes),
            .init(tag: 3, value: sealedPayloadDigest.bytes),
            .init(
                tag: 4,
                value: try recoveryDigestSequence(recipientEnvelopeDigests)
            ),
            .init(tag: 5, value: recoveryEnvelopeDigest.bytes),
            .init(
                tag: 6,
                value: try recoveryDigestSequence(purgeRequirementDigests)
            ),
            .init(
                tag: 7,
                value: try recoveryDigestSequence(purgeReceiptDigests)
            ),
            .init(tag: 8, value: try recoveryDigestSequence(credentialDigests)),
            .init(tag: 9, value: try recoveryDigestSequence(trustRecordDigests)),
        ]
    }

    /// Strictly reconstructs the exact canonical candidate-semantics record.
    public init(canonicalBytes: Data) throws {
        let fields = try RecoveryCanonicalFields(
            canonicalBytes,
            domain: .fullLossRecoveryCandidateSemantics,
            required: Array(1...9).map(UInt16.init)
        )
        try self.init(
            scopeSnapshotDigest: fields.digest(1),
            signedPolicyDigest: fields.digest(2),
            sealedPayloadDigest: fields.digest(3),
            recipientEnvelopeDigests: fields.digestSequence(4),
            recoveryEnvelopeDigest: fields.digest(5),
            purgeRequirementDigests: fields.digestSequence(6),
            purgeReceiptDigests: fields.digestSequence(7),
            credentialDigests: fields.digestSequence(8),
            trustRecordDigests: fields.digestSequence(9)
        )
        guard try self.canonicalBytes() == canonicalBytes else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
    }
}

private func recoveryDigestSequence(
    _ values: [SecretRecordDigest]
) throws -> Data {
    try SecretSyncCanonicalValue.sequence(values.map(\.bytes))
}

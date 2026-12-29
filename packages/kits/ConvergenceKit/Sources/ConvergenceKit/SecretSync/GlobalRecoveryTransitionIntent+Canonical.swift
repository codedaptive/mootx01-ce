import Foundation

extension GlobalRecoveryTransitionIntent {
    public var canonicalDomain: SecretSyncCanonicalDomain {
        .globalRecoveryTransitionIntent
    }

    /// Role-separated canonical challenge for the replacement signing key.
    public func signingPossessionChallengeBytes() throws -> Data {
        try possessionChallenge(role: .signing).canonicalBytes()
    }

    /// Role-separated canonical challenge for the replacement agreement key.
    public func agreementPossessionChallengeBytes() throws -> Data {
        try possessionChallenge(role: .agreement).canonicalBytes()
    }

    public func canonicalFields() throws -> [SecretSyncCanonicalField] {
        [
            .init(tag: 1, value: SecretSyncCanonicalValue.string(suiteIdentifier)),
            .init(tag: 2, value: SecretSyncCanonicalValue.string(appNamespace)),
            .init(tag: 3, value: SecretSyncCanonicalValue.uuid(estateID)),
            .init(tag: 4, value: SecretSyncCanonicalValue.uuid(scopeID.rawValue)),
            .init(tag: 5, value: SecretSyncCanonicalValue.uuid(challenge.requestID)),
            .init(tag: 6, value: SecretSyncCanonicalValue.uuid(challenge.challengeID)),
            .init(tag: 7, value: SecretSyncCanonicalValue.uuid(challenge.sessionID)),
            .init(tag: 8, value: challenge.nonce),
            .init(tag: 9, value: SecretSyncCanonicalValue.uint64(challenge.issuedAtMilliseconds)),
            .init(tag: 10, value: SecretSyncCanonicalValue.uint64(challenge.expiresAtMilliseconds)),
            .init(tag: 11, value: try warning.canonicalValue()),
            .init(tag: 12, value: currentCommitDigest.bytes),
            .init(tag: 13, value: currentPolicyDigest.bytes),
            .init(tag: 14, value: SecretSyncCanonicalValue.uint64(currentPolicyEpoch)),
            .init(tag: 15, value: SecretSyncCanonicalValue.uuid(currentGenerationID.rawValue)),
            .init(tag: 16, value: try currentRecoveryRecipient.canonicalValue()),
            .init(tag: 17, value: SecretSyncCanonicalValue.uuid(replacementDeviceID.rawValue)),
            .init(tag: 18, value: SecretSyncCanonicalValue.uuid(replacementCredentialID.rawValue)),
            .init(tag: 19, value: try recoverySigningDescriptor(replacementSigningPublicKey)),
            .init(tag: 20, value: try recoveryAgreementDescriptor(replacementAgreementPublicKey)),
            .init(tag: 21, value: try signingPossessionChallengeBytes()),
            .init(tag: 22, value: signingPossessionProof),
            .init(tag: 23, value: try agreementPossessionChallengeBytes()),
            .init(tag: 24, value: agreementPossessionProof),
            .init(tag: 25, value: SecretSyncCanonicalValue.uint64(candidatePolicyEpoch)),
            .init(tag: 26, value: SecretSyncCanonicalValue.uuid(candidateGenerationID.rawValue)),
            .init(tag: 27, value: candidateSignedPolicyDigest.bytes),
            .init(tag: 28, value: try replacementRecoveryRecipient.canonicalValue()),
            .init(tag: 29, value: recoveryEnvelopeDigest.bytes),
            .init(tag: 30, value: try candidateSemantics.canonicalBytes()),
            .init(tag: 31, value: SecretSyncCanonicalValue.string("all-trusted-devices-lost")),
        ]
    }

    private func possessionChallenge(
        role: FullLossRecoveryPossessionRole
    ) throws -> FullLossRecoveryPossessionChallenge {
        try FullLossRecoveryPossessionChallenge(
            role: role,
            challenge: challenge,
            scopeID: scopeID,
            currentCommitDigest: currentCommitDigest,
            candidateEpoch: candidatePolicyEpoch,
            replacementDeviceID: replacementDeviceID,
            replacementCredentialID: replacementCredentialID,
            signingPublicKey: replacementSigningPublicKey,
            agreementPublicKey: replacementAgreementPublicKey
        )
    }

    /// Strictly reconstructs the exact canonical full-loss intent.
    public init(canonicalBytes: Data) throws {
        let fields = try RecoveryCanonicalFields(
            canonicalBytes,
            domain: .globalRecoveryTransitionIntent,
            required: Array(1...31).map(UInt16.init)
        )
        guard try fields.string(31) == "all-trusted-devices-lost" else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        let warningValues = try RecoveryCanonicalFields.sequence(fields.data(11))
        guard warningValues.count == 3 else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
        let challenge = try FullLossRecoveryChallenge(
            requestID: fields.uuid(5),
            challengeID: fields.uuid(6),
            sessionID: fields.uuid(7),
            nonce: fields.data(8),
            issuedAtMilliseconds: fields.uint64(9),
            expiresAtMilliseconds: fields.uint64(10)
        )
        let currentRecovery = try RecoveryRecipientDescriptor(
            recoveryCanonicalValue: fields.data(16)
        )
        let replacementRecovery = try RecoveryRecipientDescriptor(
            recoveryCanonicalValue: fields.data(28)
        )
        let signing = try RecoveryCanonicalFields.signingDescriptor(fields.data(19))
        let agreement = try RecoveryCanonicalFields.agreementDescriptor(fields.data(20))
        try self.init(
            suiteIdentifier: fields.string(1),
            appNamespace: fields.string(2),
            estateID: fields.uuid(3),
            scopeID: SecretScopeID(fields.uuid(4)),
            challenge: challenge,
            warning: FullLossRecoveryWarningAcknowledgement(
                semanticIdentifier: try RecoveryCanonicalFields.string(warningValues[0]),
                version: try RecoveryCanonicalFields.uint16(warningValues[1]),
                acknowledgement: try RecoveryCanonicalFields.string(warningValues[2])
            ),
            currentCommitDigest: fields.digest(12),
            currentPolicyDigest: fields.digest(13),
            currentPolicyEpoch: fields.uint64(14),
            currentGenerationID: SecretGenerationID(fields.uuid(15)),
            currentRecoveryRecipient: currentRecovery,
            replacementDeviceID: TrustedDeviceID(fields.uuid(17)),
            replacementCredentialID: DeviceCredentialID(fields.uuid(18)),
            replacementSigningPublicKey: signing,
            replacementAgreementPublicKey: agreement,
            signingPossessionProof: fields.data(22),
            agreementPossessionProof: fields.data(24),
            candidatePolicyEpoch: fields.uint64(25),
            candidateGenerationID: SecretGenerationID(fields.uuid(26)),
            candidateSignedPolicyDigest: fields.digest(27),
            replacementRecoveryRecipient: replacementRecovery,
            recoveryEnvelopeDigest: fields.digest(29),
            candidateSemantics: FullLossRecoveryCandidateSemantics(
                canonicalBytes: fields.data(30)
            )
        )
        guard
            try signingPossessionChallengeBytes() == fields.data(21),
            try agreementPossessionChallengeBytes() == fields.data(23),
            try self.canonicalBytes() == canonicalBytes
        else {
            throw FullLossRecoveryContractError.invalidCanonicalShape
        }
    }
}

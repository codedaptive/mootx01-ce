// FullLossFixture.make builds the whole recovery graph in one function of about 430 lines;
// splitting its body would change code, so this file stays past the size limit.

import Foundation

@testable import ConvergenceKit

struct FullLossFixture {
    static let appNamespace = "com.codedaptive.fulcrum.tests"
    static let estateID = fixtureUUID(400)

    let currentSnapshot: SecretControlSnapshot
    let prepared: RecoveryPreparedTransition
    let externalFreshness: SecretBootstrapFreshnessCommitment
    let oldCredentialID: DeviceCredentialID
    let replacementCredentialID: DeviceCredentialID
    let currentRecoveryKey: SigningPublicKeyDescriptor
    let candidateRecoveryKey: SigningPublicKeyDescriptor
    let replacementSigningKey: SigningPublicKeyDescriptor
    let replacementAgreementKey: KeyAgreementPublicKeyDescriptor

    static func make(
        deviceReuse: ReplacementCredentialReuse = .none,
        recoveryReuse: ReplacementRecoveryReuse = .none,
        keyCollision: GlobalKeyCollision? = nil,
        signingPossessionProof: Data = Data([0x52]),
        agreementPossessionProof: Data = Data([0x53]),
        enrollmentChallengeBytes: Data? = nil,
        graphMutation: RecoveryGraphMutation? = nil
    ) throws -> FullLossFixture {
        let digester = RecoveryAuthorityDigester()
        let scopeID = SecretScopeID(fixtureUUID(401))
        let oldCredential = try normalCredential(
            device: 402,
            credential: 403,
            byte: 0x21
        )
        let oldCredentialDigest = try digester.digest(
            canonicalBytes: oldCredential.canonicalBytes()
        )
        let currentTrust = try addressed(digester) { recordDigest in
            try DeviceTrustRecord(
                recordDigest: recordDigest,
                credentialDigest: oldCredentialDigest,
                deviceID: oldCredential.deviceID,
                credentialID: oldCredential.credentialID,
                trustState: .trusted,
                effectivePolicyEpoch: 1
            )
        }
        let currentRecovery = try recoveryDescriptor(
            id: 404,
            agreementByte: 0x31,
            signingByte: 0x32
        )
        let currentGeneration = SecretGenerationID(fixtureUUID(405))
        let currentScope = try addressed(digester) { snapshotDigest in
            try SecretScopeSnapshot(
                scopeID: scopeID,
                rootRecordID: fixtureUUID(406),
                memberRecordIDs: [fixtureUUID(406)],
                snapshotDigest: snapshotDigest
            )
        }
        let currentPolicy = try SecretPolicyEpoch(
            epoch: 1,
            predecessorPolicyDigest: nil,
            scopeSnapshot: currentScope,
            generationID: currentGeneration,
            authorizedRecipientCredentialIDs: [oldCredential.credentialID],
            trustedDeviceRecordDigests: [currentTrust.recordDigest],
            recoveryRecipient: currentRecovery,
            signerCredentialID: oldCredential.credentialID
        )
        let currentSigned = try addressed(digester) { recordDigest in
            try SignedSecretPolicyEpoch(
                recordDigest: recordDigest,
                policy: currentPolicy,
                signature: Data([0x41])
            )
        }
        let currentPayload = try addressed(digester) { recordDigest in
            try SealedPayload(
                recordDigest: recordDigest,
                scopeID: scopeID,
                scopeSnapshotDigest: currentScope.snapshotDigest,
                policyEpoch: 1,
                policyDigest: currentSigned.recordDigest,
                generationID: currentGeneration,
                formatVersion: 1,
                ciphertextBytes: Data([0x42])
            )
        }
        let currentRecipient = try addressed(digester) { recordDigest in
            try RecipientKeyEnvelope(
                recordDigest: recordDigest,
                scopeID: scopeID,
                scopeSnapshotDigest: currentScope.snapshotDigest,
                policyEpoch: 1,
                policyDigest: currentSigned.recordDigest,
                generationID: currentGeneration,
                recipientCredentialID: oldCredential.credentialID,
                formatVersion: 1,
                wrappedKeyBytes: Data([0x43])
            )
        }
        let currentRecoveryEnvelope = try addressed(digester) { recordDigest in
            try RecoveryEnvelope(
                recordDigest: recordDigest,
                scopeID: scopeID,
                scopeSnapshotDigest: currentScope.snapshotDigest,
                policyEpoch: 1,
                policyDigest: currentSigned.recordDigest,
                generationID: currentGeneration,
                recoveryRecipientID: currentRecovery.recoveryRecipientID,
                formatVersion: 1,
                wrappedKeyBytes: Data([0x44])
            )
        }
        let currentRecords = try SecretControlRecords(
            state: .committed,
            signedPolicy: currentSigned,
            sealedPayload: currentPayload,
            recipientEnvelopes: [currentRecipient],
            recoveryEnvelope: currentRecoveryEnvelope,
            purgeRequirements: [],
            purgeReceipts: [],
            recoveryAuthorization: nil
        )
        let currentCommit = try addressed(digester) { recordDigest in
            try SecretTransitionCommit(
                recordDigest: recordDigest,
                scopeID: scopeID,
                policyEpoch: 1,
                predecessorCommitDigest: nil,
                policyDigest: currentSigned.recordDigest,
                scopeSnapshotDigest: currentScope.snapshotDigest,
                generationID: currentGeneration,
                sealedPayloadDigest: currentPayload.recordDigest,
                recipientEnvelopeDigests: [currentRecipient.recordDigest],
                recoveryEnvelopeDigest: currentRecoveryEnvelope.recordDigest,
                purgeRequirementDigests: [],
                purgeReceiptDigests: [],
                recoveryAuthorizationDigest: nil,
                signerCredentialID: oldCredential.credentialID,
                signature: Data([0x45])
            )
        }
        let currentSnapshot = try SecretControlSnapshot(
            commit: currentCommit,
            records: currentRecords,
            trustedDeviceRecords: [currentTrust]
        )

        let challenge = try FullLossRecoveryChallenge(
            requestID: fixtureUUID(410),
            challengeID: fixtureUUID(411),
            sessionID: fixtureUUID(412),
            nonce: Data(repeating: 0x51, count: 16),
            issuedAtMilliseconds: 1_000,
            expiresAtMilliseconds: 2_000
        )
        let replacement = try recoveryCredential(
            challenge: challenge,
            priorCredential: oldCredential,
            currentRecovery: currentRecovery,
            reuse: deviceReuse,
            keyCollision: keyCollision,
            signingPossessionProof: signingPossessionProof,
            agreementPossessionProof: agreementPossessionProof,
            enrollmentChallengeBytes: enrollmentChallengeBytes
        )
        let replacementCredentialDigest = try digester.digest(
            canonicalBytes: replacement.canonicalBytes()
        )
        let candidateOldTrust = try addressed(digester) { recordDigest in
            try DeviceTrustRecord(
                recordDigest: recordDigest,
                credentialDigest: oldCredentialDigest,
                deviceID: oldCredential.deviceID,
                credentialID: oldCredential.credentialID,
                trustState: graphMutation == .survivingOldAuthority
                    ? .trusted
                    : .revoked,
                effectivePolicyEpoch: 2
            )
        }
        let replacementTrust = try addressed(digester) { recordDigest in
            try DeviceTrustRecord(
                recordDigest: recordDigest,
                credentialDigest: replacementCredentialDigest,
                deviceID: replacement.deviceID,
                credentialID: replacement.credentialID,
                trustState: .trusted,
                effectivePolicyEpoch: 2
            )
        }
        let extraCredential = try normalCredential(
            device: 417,
            credential: 418,
            byte: 0x81
        )
        let extraCredentialDigest = try digester.digest(
            canonicalBytes: extraCredential.canonicalBytes()
        )
        let extraTrust = try addressed(digester) { recordDigest in
            try DeviceTrustRecord(
                recordDigest: recordDigest,
                credentialDigest: extraCredentialDigest,
                deviceID: extraCredential.deviceID,
                credentialID: extraCredential.credentialID,
                trustState: graphMutation == .extraTombstone
                    ? .revoked
                    : .trusted,
                effectivePolicyEpoch: 2
            )
        }
        var candidateCredentials = [oldCredential]
        var candidateTrustRecords: [DeviceTrustRecord] = []
        if graphMutation != .missingPriorTombstone {
            candidateTrustRecords.append(candidateOldTrust)
        }
        if graphMutation != .zeroReplacements {
            candidateCredentials.append(replacement)
            candidateTrustRecords.append(replacementTrust)
        }
        if graphMutation == .twoReplacements
            || graphMutation == .extraTombstone
        {
            candidateCredentials.append(extraCredential)
            candidateTrustRecords.append(extraTrust)
        }
        let candidateRecovery = try replacementRecoveryDescriptor(
            current: currentRecovery,
            priorCredential: oldCredential,
            replacementCredential: replacement,
            reuse: recoveryReuse,
            keyCollision: keyCollision
        )
        let candidateGeneration = graphMutation == .reusedGeneration
            ? currentGeneration
            : SecretGenerationID(fixtureUUID(414))
        let candidateScope = try addressed(digester) { snapshotDigest in
            try SecretScopeSnapshot(
                scopeID: scopeID,
                rootRecordID: fixtureUUID(406),
                memberRecordIDs: [fixtureUUID(406)],
                snapshotDigest: snapshotDigest
            )
        }
        let candidatePolicy = try SecretPolicyEpoch(
            epoch: 2,
            predecessorPolicyDigest: currentSigned.recordDigest,
            scopeSnapshot: candidateScope,
            generationID: candidateGeneration,
            authorizedRecipientCredentialIDs: [replacement.credentialID],
            trustedDeviceRecordDigests: candidateTrustRecords.map(\.recordDigest),
            recoveryRecipient: candidateRecovery,
            signerCredentialID: replacement.credentialID
        )
        let candidateSigned = try addressed(digester) { recordDigest in
            try SignedSecretPolicyEpoch(
                recordDigest: recordDigest,
                policy: candidatePolicy,
                signature: Data([0x71])
            )
        }
        let candidatePayload = try addressed(digester) { recordDigest in
            try SealedPayload(
                recordDigest: recordDigest,
                scopeID: scopeID,
                scopeSnapshotDigest: candidateScope.snapshotDigest,
                policyEpoch: 2,
                policyDigest: candidateSigned.recordDigest,
                generationID: candidateGeneration,
                formatVersion: 1,
                ciphertextBytes: Data([0x72])
            )
        }
        let candidateRecipient = try addressed(digester) { recordDigest in
            try RecipientKeyEnvelope(
                recordDigest: recordDigest,
                scopeID: scopeID,
                scopeSnapshotDigest: candidateScope.snapshotDigest,
                policyEpoch: 2,
                policyDigest: candidateSigned.recordDigest,
                generationID: candidateGeneration,
                recipientCredentialID: replacement.credentialID,
                formatVersion: 1,
                wrappedKeyBytes: Data([0x73])
            )
        }
        let survivingOldRecipient = try addressed(digester) { recordDigest in
            try RecipientKeyEnvelope(
                recordDigest: recordDigest,
                scopeID: scopeID,
                scopeSnapshotDigest: candidateScope.snapshotDigest,
                policyEpoch: 2,
                policyDigest: candidateSigned.recordDigest,
                generationID: candidateGeneration,
                recipientCredentialID: oldCredential.credentialID,
                formatVersion: 1,
                wrappedKeyBytes: Data([0x76])
            )
        }
        let candidateRecipients = graphMutation == .survivingOldEnvelope
            ? [candidateRecipient, survivingOldRecipient]
            : [candidateRecipient]
        let candidateRecoveryEnvelope = try addressed(digester) { recordDigest in
            try RecoveryEnvelope(
                recordDigest: recordDigest,
                scopeID: scopeID,
                scopeSnapshotDigest: candidateScope.snapshotDigest,
                policyEpoch: 2,
                policyDigest: candidateSigned.recordDigest,
                generationID: candidateGeneration,
                recoveryRecipientID: candidateRecovery.recoveryRecipientID,
                formatVersion: 1,
                wrappedKeyBytes: Data([0x74])
            )
        }
        let purge = try addressed(digester) { recordDigest in
            try PurgeRequirement(
                recordDigest: recordDigest,
                scopeID: scopeID,
                policyEpoch: 2,
                policyDigest: candidateSigned.recordDigest,
                supersededGenerationID: currentGeneration,
                replacementGenerationID: candidateGeneration,
                targetCredentialID: oldCredential.credentialID,
                requiredCategories: [.plaintext]
            )
        }
        let surrogateReceipt = try addressed(digester) { recordDigest in
            try PurgeReceipt(
                recordDigest: recordDigest,
                requirementDigest: purge.recordDigest,
                scopeID: scopeID,
                policyEpoch: 2,
                policyDigest: candidateSigned.recordDigest,
                supersededGenerationID: currentGeneration,
                replacementGenerationID: candidateGeneration,
                respondingCredentialID: replacement.credentialID,
                coveredCategories: [.plaintext],
                status: .completed,
                signerCredentialID: replacement.credentialID,
                signature: Data([0x77])
            )
        }
        let candidateReceipts = graphMutation == .surrogateReceipt
            ? [surrogateReceipt]
            : []
        let candidateCredentialDigests = try candidateCredentials.map {
            try digester.digest(canonicalBytes: $0.canonicalBytes())
        }
        let semantics = try FullLossRecoveryCandidateSemantics(
            scopeSnapshotDigest: candidateScope.snapshotDigest,
            signedPolicyDigest: candidateSigned.recordDigest,
            sealedPayloadDigest: candidatePayload.recordDigest,
            recipientEnvelopeDigests: candidateRecipients.map(\.recordDigest),
            recoveryEnvelopeDigest: candidateRecoveryEnvelope.recordDigest,
            purgeRequirementDigests: [purge.recordDigest],
            purgeReceiptDigests: candidateReceipts.map(\.recordDigest),
            credentialDigests: candidateCredentialDigests,
            trustRecordDigests: candidateTrustRecords.map(\.recordDigest)
        )
        let intent = try GlobalRecoveryTransitionIntent(
            appNamespace: appNamespace,
            estateID: estateID,
            scopeID: scopeID,
            challenge: challenge,
            warning: FullLossRecoveryWarningAcknowledgement(
                acknowledgement: "acknowledged-no-erasure-and-rollback-risk"
            ),
            currentCommitDigest: currentCommit.recordDigest,
            currentPolicyDigest: currentSigned.recordDigest,
            currentPolicyEpoch: 1,
            currentGenerationID: currentGeneration,
            currentRecoveryRecipient: currentRecovery,
            replacementDeviceID: replacement.deviceID,
            replacementCredentialID: replacement.credentialID,
            replacementSigningPublicKey: replacement.signingPublicKey,
            replacementAgreementPublicKey: replacement.keyAgreementPublicKey,
            signingPossessionProof: signingPossessionProof,
            agreementPossessionProof: agreementPossessionProof,
            candidatePolicyEpoch: 2,
            candidateGenerationID: candidateGeneration,
            candidateSignedPolicyDigest: candidateSigned.recordDigest,
            replacementRecoveryRecipient: candidateRecovery,
            recoveryEnvelopeDigest: candidateRecoveryEnvelope.recordDigest,
            candidateSemantics: semantics
        )
        let authorization = try addressed(digester) { recordDigest in
            try FullLossRecoveryAuthorization(
                recordDigest: recordDigest,
                intent: intent,
                signature: Data([0x54])
            )
        }
        let staged = try SecretControlRecords(
            state: .staged,
            signedPolicy: candidateSigned,
            sealedPayload: candidatePayload,
            recipientEnvelopes: candidateRecipients,
            recoveryEnvelope: candidateRecoveryEnvelope,
            purgeRequirements: [purge],
            purgeReceipts: candidateReceipts,
            recoveryAuthorization: authorization
        )
        let commit = try addressed(digester) { recordDigest in
            try SecretTransitionCommit(
                recordDigest: recordDigest,
                scopeID: scopeID,
                policyEpoch: 2,
                predecessorCommitDigest: currentCommit.recordDigest,
                policyDigest: candidateSigned.recordDigest,
                scopeSnapshotDigest: candidateScope.snapshotDigest,
                generationID: candidateGeneration,
                sealedPayloadDigest: candidatePayload.recordDigest,
                recipientEnvelopeDigests: candidateRecipients.map(\.recordDigest),
                recoveryEnvelopeDigest: candidateRecoveryEnvelope.recordDigest,
                purgeRequirementDigests: [purge.recordDigest],
                purgeReceiptDigests: candidateReceipts.map(\.recordDigest),
                recoveryAuthorizationDigest: authorization.recordDigest,
                signerCredentialID: replacement.credentialID,
                signature: Data([0x75])
            )
        }
        let prepared = try RecoveryPreparedTransition(
            commit: commit,
            records: staged,
            credentials: candidateCredentials,
            trustRecords: candidateTrustRecords,
            digester: digester
        )
        return try FullLossFixture(
            currentSnapshot: currentSnapshot,
            prepared: prepared,
            externalFreshness: SecretBootstrapFreshnessCommitment(
                scopeID: scopeID,
                latestPolicyEpoch: 1,
                headCommitDigest: currentCommit.recordDigest,
                policyDigest: currentSigned.recordDigest
            ),
            oldCredentialID: oldCredential.credentialID,
            replacementCredentialID: replacement.credentialID,
            currentRecoveryKey: currentRecovery.authorizationSigningPublicKey,
            candidateRecoveryKey: candidateRecovery.authorizationSigningPublicKey,
            replacementSigningKey: replacement.signingPublicKey,
            replacementAgreementKey: replacement.keyAgreementPublicKey
        )
    }
}

private func addressed<T: SecretSyncCanonicalEncodable>(
    _ digester: RecoveryAuthorityDigester,
    build: (SecretRecordDigest) throws -> T
) throws -> T {
    let zero = try digest(0)
    let provisional = try build(zero)
    return try build(
        digester.digest(canonicalBytes: provisional.canonicalBytes())
    )
}

private func fixtureUUID(_ suffix: Int) -> UUID {
    UUID(
        uuidString: String(
            format: "A0000000-0000-0000-0000-%012d",
            suffix
        )
    )!
}

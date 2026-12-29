// U5PolicyFixture: an entry carrying a full-loss recovery authorization.
@testable import ConvergenceKitCloudKitTestSupport
import CloudKit
@testable import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

extension U5PolicyFixture {
    static func entryWithRecoveryAuthorization(
        _ fixture: U5PolicyFixture,
        current: U5PolicyFixture? = nil,
        issuedAtMilliseconds: UInt64 = 1_000,
        expiresAtMilliseconds: UInt64 = 2_000
    ) throws -> SecretPolicyStoreEntry {
        let original = fixture.entry
        let policy = original.records.signedPolicy.policy
        let replacementRecovery = try #require(policy.recoveryRecipient)
        let recoveryEnvelope = try #require(original.records.recoveryEnvelope)
        let replacementCredential = try #require(
            original.credentials.first {
                $0.credentialID == original.commit.signerCredentialID
            }
        )
        let currentRecovery = try RecoveryRecipientDescriptor(
            recoveryRecipientID: uuid(0x91),
            keyAgreementPublicKey: KeyAgreementPublicKeyDescriptor(
                algorithmIdentifier: RecoveryRecipientDescriptor
                    .agreementAlgorithmIdentifier,
                keyIdentifier: Data([0x92]),
                publicKeyBytes: Data([0x04])
                    + Data(repeating: 0x93, count: 64)
            ),
            authorizationSigningPublicKey: SigningPublicKeyDescriptor(
                algorithmIdentifier: RecoveryRecipientDescriptor
                    .authorizationSigningAlgorithmIdentifier,
                keyIdentifier: Data([0x94]),
                publicKeyBytes: Data([0x04])
                    + Data(repeating: 0x95, count: 64)
            )
        )
        let credentialDigests = try original.credentials.map {
            try digester.digest(canonicalBytes: $0.canonicalBytes())
        }
        let semantics = try FullLossRecoveryCandidateSemantics(
            scopeSnapshotDigest: original.commit.scopeSnapshotDigest,
            signedPolicyDigest: original.commit.policyDigest,
            sealedPayloadDigest: original.commit.sealedPayloadDigest,
            recipientEnvelopeDigests: original.commit.recipientEnvelopeDigests,
            recoveryEnvelopeDigest: recoveryEnvelope.recordDigest,
            purgeRequirementDigests: original.commit.purgeRequirementDigests,
            purgeReceiptDigests: [],
            credentialDigests: credentialDigests,
            trustRecordDigests: original.trustRecords.map(\.recordDigest)
        )
        let challenge = try FullLossRecoveryChallenge(
            requestID: uuid(0x96),
            challengeID: uuid(0x97),
            sessionID: uuid(0x98),
            nonce: Data(repeating: 0x99, count: 16),
            issuedAtMilliseconds: issuedAtMilliseconds,
            expiresAtMilliseconds: expiresAtMilliseconds
        )
        let intent = try GlobalRecoveryTransitionIntent(
            appNamespace: "com.codedaptive.cloudkit.tests",
            estateID: uuid(0x9A),
            scopeID: original.commit.scopeID,
            challenge: challenge,
            warning: FullLossRecoveryWarningAcknowledgement(
                acknowledgement: "acknowledged-no-erasure-and-rollback-risk"
            ),
            currentCommitDigest: try current?.entry.commit.recordDigest
                ?? digest(0x9B),
            currentPolicyDigest: try current?.entry.commit.policyDigest
                ?? digest(0x9C),
            currentPolicyEpoch: current?.entry.commit.policyEpoch
                ?? original.commit.policyEpoch - 1,
            currentGenerationID: current?.entry.commit.generationID
                ?? SecretGenerationID(uuid(0x9D)),
            currentRecoveryRecipient: current?.entry.records.signedPolicy
                .policy.recoveryRecipient ?? currentRecovery,
            replacementDeviceID: replacementCredential.deviceID,
            replacementCredentialID: replacementCredential.credentialID,
            replacementSigningPublicKey: replacementCredential.signingPublicKey,
            replacementAgreementPublicKey: replacementCredential.keyAgreementPublicKey,
            signingPossessionProof: Data([0x9E]),
            agreementPossessionProof: Data([0x9F]),
            candidatePolicyEpoch: original.commit.policyEpoch,
            candidateGenerationID: original.commit.generationID,
            candidateSignedPolicyDigest: original.commit.policyDigest,
            replacementRecoveryRecipient: replacementRecovery,
            recoveryEnvelopeDigest: recoveryEnvelope.recordDigest,
            candidateSemantics: semantics
        )
        let authorization = try contentAddressed { recordDigest in
            try FullLossRecoveryAuthorization(
                recordDigest: recordDigest,
                intent: intent,
                signature: Data([0xA0])
            )
        }
        let records = try SecretControlRecords(
            state: .staged,
            signedPolicy: original.records.signedPolicy,
            sealedPayload: original.records.sealedPayload,
            recipientEnvelopes: original.records.recipientEnvelopes,
            recoveryEnvelope: recoveryEnvelope,
            purgeRequirements: original.records.purgeRequirements,
            purgeReceipts: [],
            recoveryAuthorization: authorization
        )
        let commit = try contentAddressed { recordDigest in
            try SecretTransitionCommit(
                recordDigest: recordDigest,
                scopeID: original.commit.scopeID,
                policyEpoch: original.commit.policyEpoch,
                predecessorCommitDigest: original.commit.predecessorCommitDigest,
                policyDigest: original.commit.policyDigest,
                scopeSnapshotDigest: original.commit.scopeSnapshotDigest,
                generationID: original.commit.generationID,
                sealedPayloadDigest: original.commit.sealedPayloadDigest,
                recipientEnvelopeDigests: original.commit.recipientEnvelopeDigests,
                recoveryEnvelopeDigest: original.commit.recoveryEnvelopeDigest,
                purgeRequirementDigests: original.commit.purgeRequirementDigests,
                purgeReceiptDigests: [],
                recoveryAuthorizationDigest: authorization.recordDigest,
                signerCredentialID: original.commit.signerCredentialID,
                signature: original.commit.signature
            )
        }
        return try SecretPolicyStoreEntry(
            commit: commit,
            records: records,
            credentials: original.credentials,
            trustRecords: original.trustRecords,
            digester: digester
        )
    }
}

import Foundation
import Testing
@testable import ConvergenceKit

extension SecretSyncContractTests {
    @Test("signed enrollment requires the expected challenge and authority")
    func signedEnrollmentFailsClosed() throws {
        let candidate = try enrolledCredential()
        let authority = try authorityCredential()
        let verifier = BindingSignatureVerifier(
            acceptedBytesBySignature: [
                Data([0x33]): try candidate.enrollmentSigningBytes(),
            ]
        )

        try SecretPolicyValidator.validateEnrollment(
            candidate,
            expectedChallengeID: candidate.enrollmentProof.challengeID,
            authorityCredential: authority,
            signatureVerifier: verifier
        )

        expectPolicyError(.enrollmentChallengeMismatch) {
            try SecretPolicyValidator.validateEnrollment(
                candidate,
                expectedChallengeID: UUID(),
                authorityCredential: authority,
                signatureVerifier: verifier
            )
        }
        expectPolicyError(.signatureRejected) {
            try SecretPolicyValidator.validateEnrollment(
                candidate,
                expectedChallengeID: candidate.enrollmentProof.challengeID,
                authorityCredential: authority,
                signatureVerifier: BindingSignatureVerifier(
                    acceptedBytesBySignature: [:]
                )
            )
        }

        let substituted = try TrustedDeviceCredential(
            deviceID: TrustedDeviceID(UUID()),
            credentialID: candidate.credentialID,
            credentialVersion: candidate.credentialVersion,
            status: candidate.status,
            signingPublicKey: SigningPublicKeyDescriptor(
                algorithmIdentifier: candidate.signingPublicKey
                    .algorithmIdentifier,
                keyIdentifier: Data([0xD1]),
                publicKeyBytes: Data([0xD2])
            ),
            keyAgreementPublicKey: candidate.keyAgreementPublicKey,
            enrollmentProof: candidate.enrollmentProof
        )
        expectPolicyError(.signatureRejected) {
            try SecretPolicyValidator.validateEnrollment(
                substituted,
                expectedChallengeID: substituted.enrollmentProof.challengeID,
                authorityCredential: authority,
                signatureVerifier: verifier
            )
        }
    }

    @Test("complete staged records validate before becoming a control snapshot")
    func completeStagedTransitionValidates() throws {
        let fixture = try TransitionFixture()

        let snapshot = try SecretPolicyValidator.validateTransition(
            currentSnapshot: fixture.currentSnapshot,
            stagedRecords: fixture.records,
            commit: fixture.commit,
            trustedCredentials: fixture.trustedCredentials,
            trustedDeviceRecords: fixture.trustRecords,
            knownCompetingChildDigests: [],
            externalFreshness: fixture.externalFreshness,
            digester: fixture.digester,
            signatureVerifier: TestSignatureVerifier(
                acceptedSignatures: fixture.acceptedSignatures
            )
        )

        #expect(snapshot.commit.recordDigest == fixture.commit.recordDigest)
        #expect(snapshot.records.state == .committed)
        #expect(snapshot.records.signedPolicy == fixture.records.signedPolicy)
        #expect(snapshot.state == .committed)
    }

    @Test("monotonic validation rejects rollback, epoch forks, and sibling forks")
    func monotonicAndForkValidationFailsClosed() throws {
        let fixture = try TransitionFixture()

        expectPolicyError(.lowerEpoch) {
            try SecretPolicyValidator.validateMonotonicTransition(
                currentHead: fixture.commitWith(epoch: 3, digestByte: 0x81),
                candidate: fixture.commit,
                knownCompetingChildDigests: []
            )
        }
        expectPolicyError(.sameEpochFork) {
            try SecretPolicyValidator.validateMonotonicTransition(
                currentHead: fixture.commitWith(epoch: 2, digestByte: 0x82),
                candidate: fixture.commit,
                knownCompetingChildDigests: []
            )
        }
        expectPolicyError(.wrongPredecessor) {
            try SecretPolicyValidator.validateMonotonicTransition(
                currentHead: fixture.currentSnapshot.commit,
                candidate: fixture.commitWith(
                    epoch: 2,
                    digestByte: 0x83,
                    predecessorDigest: digest(0x84)
                ),
                knownCompetingChildDigests: []
            )
        }
        expectPolicyError(.samePredecessorForkDecisionRequired) {
            try SecretPolicyValidator.validateMonotonicTransition(
                currentHead: fixture.currentSnapshot.commit,
                candidate: fixture.commit,
                knownCompetingChildDigests: [try digest(0x85)]
            )
        }
    }

    @Test("routine recipients require active epoch-valid matching trust")
    func recipientTrustFailsClosed() throws {
        let fixture = try TransitionFixture()

        expectPolicyError(.recipientNotTrusted) {
            _ = try fixture.validate(
                trustedCredentials: [
                    fixture.signerCredential,
                    fixture.removedCredential,
                ]
            )
        }

        let revoked = try fixtureCredential(
            deviceUUID: fixture.recipientCredential.deviceID.rawValue.uuidString,
            credentialUUID: fixture.recipientCredential.credentialID.rawValue
                .uuidString,
            byte: 0xC0,
            status: .revoked
        )
        expectPolicyError(.recipientNotTrusted) {
            _ = try fixture.validate(
                trustedCredentials: [
                    fixture.signerCredential,
                    revoked,
                    fixture.removedCredential,
                ]
            )
        }

        var wrongDeviceRecords = fixture.trustRecords.filter {
            $0.credentialID != fixture.recipientCredential.credentialID
        }
        wrongDeviceRecords.append(
            try DeviceTrustRecord(
                recordDigest: digest(0x51),
                credentialDigest: digest(0x54),
                deviceID: TrustedDeviceID(UUID()),
                credentialID: fixture.recipientCredential.credentialID,
                trustState: .trusted,
                effectivePolicyEpoch: 1
            )
        )
        expectPolicyError(.trustedDeviceMismatch) {
            _ = try fixture.validate(trustedDeviceRecords: wrongDeviceRecords)
        }

        var futureRecords = fixture.trustRecords.filter {
            $0.credentialID != fixture.recipientCredential.credentialID
        }
        futureRecords.append(
            try DeviceTrustRecord(
                recordDigest: digest(0x51),
                credentialDigest: digest(0x54),
                deviceID: fixture.recipientCredential.deviceID,
                credentialID: fixture.recipientCredential.credentialID,
                trustState: .trusted,
                effectivePolicyEpoch: 3
            )
        )
        expectPolicyError(.trustRecordNotEffective) {
            _ = try fixture.validate(trustedDeviceRecords: futureRecords)
        }

        let forged = try DeviceTrustRecord(
            recordDigest: digest(0x51),
            credentialDigest: digest(0xFE),
            deviceID: fixture.recipientCredential.deviceID,
            credentialID: fixture.recipientCredential.credentialID,
            trustState: .trusted,
            effectivePolicyEpoch: 1
        )
        let forgedRecords = fixture.trustRecords.filter {
            $0.credentialID != fixture.recipientCredential.credentialID
        } + [forged]
        expectPolicyError(.digestMismatch(domain: .deviceTrustRecord)) {
            _ = try fixture.validate(
                trustedDeviceRecords: forgedRecords,
                usingDigester: fixture.digester
            )
        }

        let revokedRecord = try DeviceTrustRecord(
            recordDigest: digest(0x5B),
            credentialDigest: digest(0x54),
            deviceID: fixture.recipientCredential.deviceID,
            credentialID: fixture.recipientCredential.credentialID,
            trustState: .revoked,
            effectivePolicyEpoch: 2
        )
        let replayedOldTrust = try DeviceTrustRecord(
            recordDigest: digest(0x51),
            credentialDigest: digest(0x54),
            deviceID: fixture.recipientCredential.deviceID,
            credentialID: fixture.recipientCredential.credentialID,
            trustState: .trusted,
            effectivePolicyEpoch: 1
        )
        expectPolicyError(.staleTrustRecord) {
            try SecretPolicyValidator.validateTrustRecordTransition(
                current: [revokedRecord],
                candidate: [replayedOldTrust]
            )
        }
        let pendingAfterRevocation = try DeviceTrustRecord(
            recordDigest: digest(0x5C),
            credentialDigest: revokedRecord.credentialDigest,
            deviceID: revokedRecord.deviceID,
            credentialID: revokedRecord.credentialID,
            trustState: .pendingEnrollment,
            effectivePolicyEpoch: 3
        )
        expectPolicyError(.revokedCredentialReplay) {
            try SecretPolicyValidator.validateTrustRecordTransition(
                current: [revokedRecord],
                candidate: [pendingAfterRevocation]
            )
        }
    }
}

private func expectPolicyError(
    _ expected: SecretPolicyValidationError,
    _ operation: () throws -> Void
) {
    do {
        try operation()
        Issue.record("Expected \(expected)")
    } catch let error as SecretPolicyValidationError {
        #expect(error == expected)
    } catch {
        Issue.record("Unexpected error: \(error)")
    }
}

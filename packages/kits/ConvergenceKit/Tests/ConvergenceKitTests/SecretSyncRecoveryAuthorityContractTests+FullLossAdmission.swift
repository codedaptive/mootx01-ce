import Foundation
import Testing

@testable import ConvergenceKit

extension SecretSyncRecoveryAuthorityContractTests {
    @Test("full-loss admission revokes old trust and installs one replacement")
    func fullLossAdmissionIsAtomic() throws {
        let fixture = try FullLossFixture.make()
        let snapshot = try fixture.validate()

        #expect(snapshot.state == .committed)
        #expect(
            snapshot.trustedDeviceRecords.filter { $0.trustState == .trusted }
                .map(\.credentialID) == [fixture.replacementCredentialID]
        )
        #expect(
            snapshot.trustedDeviceRecords.contains {
                $0.credentialID == fixture.oldCredentialID
                    && $0.trustState == .revoked
            }
        )
        #expect(snapshot.records.purgeReceipts.isEmpty)
    }

    @Test("full-loss challenge expires at the half-open boundary")
    func fullLossAdmissionRejectsExpiredChallenge() throws {
        let fixture = try FullLossFixture.make()
        expectPolicyError(.fullLossRecoveryChallengeExpired) {
            _ = try fixture.validate(nowMilliseconds: 2_000)
        }
    }

    @Test("candidate recovery key cannot authorize replacement of current key")
    func candidateRecoveryKeyIsNotAuthority() throws {
        let fixture = try FullLossFixture.make()
        expectPolicyError(.fullLossRecoveryProofRejected) {
            _ = try fixture.validate(
                recoveryVerifier: RecoveryAuthorityVerifier(
                    expectedAuthorizationKey: fixture.candidateRecoveryKey,
                    expectedSigningKey: fixture.replacementSigningKey,
                    expectedAgreementKey: fixture.replacementAgreementKey,
                    acceptSigningPossession: true,
                    acceptAgreementPossession: true
                )
            )
        }
    }

    @Test("both independent replacement-key possession proofs are required")
    func bothPossessionProofsAreRequired() throws {
        let fixture = try FullLossFixture.make()
        expectPolicyError(.fullLossRecoveryProofRejected) {
            _ = try fixture.validate(
                recoveryVerifier: RecoveryAuthorityVerifier(
                    expectedAuthorizationKey: fixture.currentRecoveryKey,
                    expectedSigningKey: fixture.replacementSigningKey,
                    expectedAgreementKey: fixture.replacementAgreementKey,
                    acceptSigningPossession: true,
                    acceptAgreementPossession: false
                )
            )
        }
    }

    @Test("each replacement-key possession proof rejects independently")
    func wrongPossessionProofsRejectIndependently() throws {
        let wrongSigning = try FullLossFixture.make(
            signingPossessionProof: Data([0x99])
        )
        expectPolicyError(.fullLossRecoveryProofRejected) {
            _ = try wrongSigning.validate()
        }

        let wrongAgreement = try FullLossFixture.make(
            agreementPossessionProof: Data([0x99])
        )
        expectPolicyError(.fullLossRecoveryProofRejected) {
            _ = try wrongAgreement.validate()
        }

        let substituted = try FullLossFixture.make(
            signingPossessionProof: Data([0x53]),
            agreementPossessionProof: Data([0x52])
        )
        expectPolicyError(.fullLossRecoveryProofRejected) {
            _ = try substituted.validate()
        }
    }

    @Test("replacement enrollment binds the exact recovery challenge nonce")
    func replacementEnrollmentRejectsWrongChallengeBytes() throws {
        let fixture = try FullLossFixture.make(
            enrollmentChallengeBytes: Data(repeating: 0x98, count: 16)
        )
        expectPolicyError(.fullLossRecoveryTrustMismatch) {
            _ = try fixture.validate()
        }
    }

    @Test("empty replacement-key possession proofs cannot form an intent")
    func absentPossessionProofsRejectIndependently() {
        expectAnyRejection {
            _ = try FullLossFixture.make(signingPossessionProof: Data())
        }
        expectAnyRejection {
            _ = try FullLossFixture.make(agreementPossessionProof: Data())
        }
    }

    @Test("known competing child blocks break-glass admission")
    func competingChildBlocksRecovery() throws {
        let fixture = try FullLossFixture.make()
        expectPolicyError(.samePredecessorForkDecisionRequired) {
            _ = try fixture.validate(
                knownCompetingChildDigests: [digest(0xF0)]
            )
        }
    }

    @Test("an accepted proof cannot replay after the head advances")
    func acceptedProofCannotReplayAfterCAS() throws {
        let fixture = try FullLossFixture.make()
        let accepted = try fixture.validate()
        expectPolicyError(.replayedHead) {
            _ = try fixture.validate(currentSnapshot: accepted)
        }
    }

    @Test(
        "full-loss graph rejects replacement, tombstone, envelope, and receipt drift",
        arguments: RecoveryGraphMutation.allCases
    )
    fileprivate func malformedRecoveryGraphsReject(
        _ mutation: RecoveryGraphMutation
    ) throws {
        expectAnyRejection {
            let fixture = try FullLossFixture.make(graphMutation: mutation)
            _ = try fixture.validate()
        }
    }

    @Test("ordinary transition admission cannot consume recovery authority")
    func normalAdmissionRejectsRecoveryProof() throws {
        let fixture = try FullLossFixture.make()
        let entry = fixture.prepared.entry
        expectPolicyError(.recoveryAuthorizationUnexpected) {
            _ = try SecretPolicyValidator.validateTransition(
                currentSnapshot: fixture.currentSnapshot,
                stagedRecords: entry.records,
                commit: entry.commit,
                trustedCredentials: entry.credentials,
                trustedDeviceRecords: entry.trustRecords,
                knownCompetingChildDigests: [],
                externalFreshness: fixture.externalFreshness,
                digester: RecoveryAuthorityDigester(),
                signatureVerifier: ReplacementSignatureVerifier()
            )
        }
    }

    @Test("full-loss recovery requires a fresh replacement device identifier")
    func replacementDeviceIdentifierMustBeFresh() throws {
        let fixture = try FullLossFixture.make(deviceReuse: .deviceID)
        expectPolicyError(.fullLossRecoveryTrustMismatch) {
            _ = try fixture.validate()
        }
    }

    @Test("full-loss recovery rejects a reused signing key")
    func replacementSigningKeyMustBeFresh() throws {
        let fixture = try FullLossFixture.make(deviceReuse: .signingKey)
        expectPolicyError(.fullLossRecoveryTrustMismatch) {
            _ = try fixture.validate()
        }
    }

    @Test("full-loss recovery rejects a reused agreement key")
    func replacementAgreementKeyMustBeFresh() throws {
        let fixture = try FullLossFixture.make(deviceReuse: .agreementKey)
        expectPolicyError(.fullLossRecoveryTrustMismatch) {
            _ = try fixture.validate()
        }
    }

    @Test("full-loss recovery rejects cross-role device key reuse")
    func replacementDeviceKeysMustNotCrossRoles() throws {
        let fixture = try FullLossFixture.make(
            deviceReuse: .signingFromPriorAgreement
        )
        expectPolicyError(.fullLossRecoveryTrustMismatch) {
            _ = try fixture.validate()
        }
    }

    @Test("replacement recovery requires a fresh recipient identifier")
    func replacementRecoveryIdentifierMustBeFresh() throws {
        let fixture = try FullLossFixture.make(recoveryReuse: .recipientID)
        expectPolicyError(.fullLossRecoveryCandidateMismatch) {
            _ = try fixture.validate()
        }
    }

    @Test("replacement recovery rejects a reused agreement key")
    func replacementRecoveryAgreementKeyMustBeFresh() throws {
        let fixture = try FullLossFixture.make(recoveryReuse: .agreementKey)
        expectPolicyError(.fullLossRecoveryTrustMismatch) {
            _ = try fixture.validate()
        }
    }

    @Test("replacement recovery rejects a reused authorization key")
    func replacementRecoveryAuthorizationKeyMustBeFresh() throws {
        let fixture = try FullLossFixture.make(recoveryReuse: .authorizationKey)
        expectPolicyError(.fullLossRecoveryTrustMismatch) {
            _ = try fixture.validate()
        }
    }

    @Test("replacement recovery agreement keys cannot reuse authorization keys")
    func replacementRecoveryAgreementKeyMustNotCrossRoles() throws {
        let fixture = try FullLossFixture.make(
            recoveryReuse: .agreementFromPriorAuthorization
        )
        expectPolicyError(.fullLossRecoveryTrustMismatch) {
            _ = try fixture.validate()
        }
    }

    @Test("replacement recovery authorization keys cannot reuse agreement keys")
    func replacementRecoveryAuthorizationKeyMustNotCrossRoles() throws {
        let fixture = try FullLossFixture.make(
            recoveryReuse: .authorizationFromPriorAgreement
        )
        expectPolicyError(.fullLossRecoveryTrustMismatch) {
            _ = try fixture.validate()
        }
    }

    @Test(
        "replacement key roles reject identifier and public-byte collisions",
        arguments: GlobalKeyCollision.allCases
    )
    fileprivate func replacementKeyRolesAreGloballyDistinct(
        _ collision: GlobalKeyCollision
    ) throws {
        let fixture = try FullLossFixture.make(keyCollision: collision)
        expectPolicyError(.fullLossRecoveryTrustMismatch) {
            _ = try fixture.validate()
        }
    }
}

private func expectPolicyError(
    _ expected: SecretPolicyValidationError,
    _ operation: () throws -> Void
) {
    do {
        try operation()
        Issue.record("Expected policy validation error")
    } catch let error as SecretPolicyValidationError {
        #expect(error == expected)
    } catch {
        Issue.record("Unexpected error")
    }
}

private func expectAnyRejection(_ operation: () throws -> Void) {
    do {
        try operation()
        Issue.record("Expected fail-closed rejection")
    } catch {
        // Construction, store-integrity, and policy-admission guards are all
        // valid fail-closed boundaries for malformed recovery graphs.
    }
}

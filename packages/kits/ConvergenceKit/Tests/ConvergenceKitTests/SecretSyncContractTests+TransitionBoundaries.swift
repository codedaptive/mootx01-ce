import Foundation
import Testing
@testable import ConvergenceKit

extension SecretSyncContractTests {
    @Test("purge coverage and staged references must be complete and exact")
    func stagedSetCompletenessFailsClosed() throws {
        let fixture = try TransitionFixture()
        let missingReceiptRecords = try SecretControlRecords(
            state: .staged,
            signedPolicy: fixture.records.signedPolicy,
            sealedPayload: fixture.records.sealedPayload,
            recipientEnvelopes: fixture.records.recipientEnvelopes,
            recoveryEnvelope: fixture.records.recoveryEnvelope,
            purgeRequirements: fixture.records.purgeRequirements,
            purgeReceipts: [],
            recoveryAuthorization: nil
        )

        expectPolicyError(.incompletePurgeReceipts) {
            _ = try SecretPolicyValidator.validateTransition(
                currentSnapshot: fixture.currentSnapshot,
                stagedRecords: missingReceiptRecords,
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
        }
    }

    @Test("audience contraction requires exact transition-bound purge evidence")
    func purgeBindingFailsClosed() throws {
        let fixture = try TransitionFixture()
        let emptyRecords = try SecretControlRecords(
            state: .staged,
            signedPolicy: fixture.records.signedPolicy,
            sealedPayload: fixture.records.sealedPayload,
            recipientEnvelopes: fixture.records.recipientEnvelopes,
            recoveryEnvelope: fixture.records.recoveryEnvelope,
            purgeRequirements: [],
            purgeReceipts: [],
            recoveryAuthorization: nil
        )
        let emptyCommit = try fixture.commitReplacingPurge(
            requirementDigests: [],
            receiptDigests: []
        )
        expectPolicyError(.purgeCoverageMismatch) {
            _ = try fixture.validate(records: emptyRecords, commit: emptyCommit)
        }

        let original = try #require(fixture.records.purgeRequirements.first)
        let wrongRequirements = try [
            PurgeRequirement(
                recordDigest: original.recordDigest,
                scopeID: SecretScopeID(UUID()),
                policyEpoch: original.policyEpoch,
                policyDigest: original.policyDigest,
                supersededGenerationID: original.supersededGenerationID,
                replacementGenerationID: original.replacementGenerationID,
                targetCredentialID: original.targetCredentialID,
                requiredCategories: original.requiredCategories
            ),
            PurgeRequirement(
                recordDigest: original.recordDigest,
                scopeID: original.scopeID,
                policyEpoch: 3,
                policyDigest: original.policyDigest,
                supersededGenerationID: original.supersededGenerationID,
                replacementGenerationID: original.replacementGenerationID,
                targetCredentialID: original.targetCredentialID,
                requiredCategories: original.requiredCategories
            ),
            PurgeRequirement(
                recordDigest: original.recordDigest,
                scopeID: original.scopeID,
                policyEpoch: original.policyEpoch,
                policyDigest: digest(0xEE),
                supersededGenerationID: original.supersededGenerationID,
                replacementGenerationID: original.replacementGenerationID,
                targetCredentialID: original.targetCredentialID,
                requiredCategories: original.requiredCategories
            ),
            PurgeRequirement(
                recordDigest: original.recordDigest,
                scopeID: original.scopeID,
                policyEpoch: original.policyEpoch,
                policyDigest: original.policyDigest,
                supersededGenerationID: SecretGenerationID(UUID()),
                replacementGenerationID: original.replacementGenerationID,
                targetCredentialID: original.targetCredentialID,
                requiredCategories: original.requiredCategories
            ),
            PurgeRequirement(
                recordDigest: original.recordDigest,
                scopeID: original.scopeID,
                policyEpoch: original.policyEpoch,
                policyDigest: original.policyDigest,
                supersededGenerationID: original.supersededGenerationID,
                replacementGenerationID: SecretGenerationID(UUID()),
                targetCredentialID: original.targetCredentialID,
                requiredCategories: original.requiredCategories
            ),
        ]
        for wrongRequirement in wrongRequirements {
            let wrongRecords = try SecretControlRecords(
                state: .staged,
                signedPolicy: fixture.records.signedPolicy,
                sealedPayload: fixture.records.sealedPayload,
                recipientEnvelopes: fixture.records.recipientEnvelopes,
                recoveryEnvelope: fixture.records.recoveryEnvelope,
                purgeRequirements: [wrongRequirement],
                purgeReceipts: fixture.records.purgeReceipts,
                recoveryAuthorization: nil
            )
            expectPolicyError(.purgeCoverageMismatch) {
                _ = try fixture.validate(records: wrongRecords)
            }
        }
    }

    @Test("current head must be committed, same-scope, and rotate generation")
    func currentHeadBoundaryFailsClosed() throws {
        let fixture = try TransitionFixture()

        expectPolicyError(.scopeMismatch) {
            try SecretPolicyValidator.validateMonotonicTransition(
                currentHead: fixture.currentSnapshot.commit,
                candidate: fixture.commitWith(
                    epoch: 2,
                    digestByte: 0x90,
                    scopeID: SecretScopeID(UUID())
                ),
                knownCompetingChildDigests: []
            )
        }
        expectPolicyError(.generationNotRotated) {
            try SecretPolicyValidator.validateMonotonicTransition(
                currentHead: fixture.currentSnapshot.commit,
                candidate: fixture.commitWith(
                    epoch: 2,
                    digestByte: 0x91,
                    generationID: fixture.currentSnapshot.commit.generationID
                ),
                knownCompetingChildDigests: []
            )
        }
        expectPolicyError(.currentHeadNotCommitted) {
            _ = try SecretControlSnapshot(
                commit: fixture.currentSnapshot.commit,
                records: fixture.records,
                trustedDeviceRecords: fixture.trustRecords
            )
        }
    }

    @Test("local state cannot authorize bootstrap without an exact external anchor")
    func externalFreshnessFailsClosed() throws {
        let fixture = try TransitionFixture()
        let staleLocal = try SecretBootstrapFreshnessCommitment(
            scopeID: scopeID,
            latestPolicyEpoch: fixture.commit.policyEpoch + 1,
            headCommitDigest: digest(0x86),
            policyDigest: digest(0x87)
        )

        expectPolicyError(.staleExternalFreshness) {
            try SecretPolicyValidator.validateBootstrapFreshness(
                localCommit: fixture.commit,
                against: staleLocal
            )
        }

        let forkedAnchor = try SecretBootstrapFreshnessCommitment(
            scopeID: scopeID,
            latestPolicyEpoch: fixture.commit.policyEpoch,
            headCommitDigest: digest(0x88),
            policyDigest: fixture.commit.policyDigest
        )
        expectPolicyError(.externalFreshnessFork) {
            try SecretPolicyValidator.validateBootstrapFreshness(
                localCommit: fixture.commit,
                against: forkedAnchor
            )
        }
    }

    @Test("tampered staged bytes and rejected signatures cannot authorize")
    func tamperAndSignatureValidationFailClosed() throws {
        let fixture = try TransitionFixture()

        expectPolicyError(
            .digestMismatch(domain: .secretScopeSnapshot)
        ) {
            _ = try SecretPolicyValidator.validateTransition(
                currentSnapshot: fixture.currentSnapshot,
                stagedRecords: fixture.records,
                commit: fixture.commit,
                trustedCredentials: fixture.trustedCredentials,
                trustedDeviceRecords: fixture.trustRecords,
                knownCompetingChildDigests: [],
                externalFreshness: fixture.externalFreshness,
                digester: ConstantDigesting(value: digest(0xFF)),
                signatureVerifier: TestSignatureVerifier(
                    acceptedSignatures: fixture.acceptedSignatures
                )
            )
        }

        expectPolicyError(.signatureRejected) {
            _ = try SecretPolicyValidator.validateTransition(
                currentSnapshot: fixture.currentSnapshot,
                stagedRecords: fixture.records,
                commit: fixture.commit,
                trustedCredentials: fixture.trustedCredentials,
                trustedDeviceRecords: fixture.trustRecords,
                knownCompetingChildDigests: [],
                externalFreshness: fixture.externalFreshness,
                digester: fixture.digester,
                signatureVerifier: TestSignatureVerifier(
                    acceptedSignatures: []
                )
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

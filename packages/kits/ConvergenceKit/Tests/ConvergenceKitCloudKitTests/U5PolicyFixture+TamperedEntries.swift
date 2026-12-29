// U5PolicyFixture: entries with a wrong payload scope, an unauthorized recipient or bad purge evidence, and the rebuild they share. Over 150 lines: the builders and the rebuild they all call stay in one extension.
@testable import ConvergenceKitCloudKitTestSupport
import CloudKit
@testable import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

extension U5PolicyFixture {
    static func entryWithWrongPayloadScope(
        _ fixture: U5PolicyFixture
    ) throws -> SecretPolicyStoreEntry {
        let original = fixture.entry.records.sealedPayload
        let payload = try contentAddressed { digest in
            try SealedPayload(
                recordDigest: digest,
                scopeID: SecretScopeID(uuid(0x41)),
                scopeSnapshotDigest: original.scopeSnapshotDigest,
                policyEpoch: original.policyEpoch,
                policyDigest: original.policyDigest,
                generationID: original.generationID,
                formatVersion: original.formatVersion,
                ciphertextBytes: original.ciphertextBytes
            )
        }
        return try rebuiltEntry(fixture, payload: payload)
    }

    static func entryWithUnauthorizedRecipient(
        _ fixture: U5PolicyFixture
    ) throws -> SecretPolicyStoreEntry {
        guard let original = fixture.entry.records.recipientEnvelopes.first else {
            throw SecretSyncCloudKitPolicyStoreError.incompleteRecordSet
        }
        let recipient = try contentAddressed { digest in
            try RecipientKeyEnvelope(
                recordDigest: digest,
                scopeID: original.scopeID,
                scopeSnapshotDigest: original.scopeSnapshotDigest,
                policyEpoch: original.policyEpoch,
                policyDigest: original.policyDigest,
                generationID: original.generationID,
                recipientCredentialID: DeviceCredentialID(uuid(0x42)),
                formatVersion: original.formatVersion,
                wrappedKeyBytes: original.wrappedKeyBytes
            )
        }
        return try rebuiltEntry(fixture, recipients: [recipient])
    }

    static func entryWithInvalidPurgeReceipt(
        _ fixture: U5PolicyFixture
    ) throws -> SecretPolicyStoreEntry {
        try entryWithPurgeTombstone(
            fixture,
            supersededGenerationID: SecretGenerationID(uuid(0x43)),
            status: .partial
        )
    }

    static func entryWithExtraPurgeTarget(
        _ fixture: U5PolicyFixture,
        predecessor: U5PolicyFixture
    ) throws -> SecretPolicyStoreEntry {
        try entryWithPurgeTombstone(
            fixture,
            supersededGenerationID: predecessor.entry.commit.generationID,
            status: .completed
        )
    }

    private static func entryWithPurgeTombstone(
        _ fixture: U5PolicyFixture,
        supersededGenerationID: SecretGenerationID,
        status: PurgeReceiptStatus
    ) throws -> SecretPolicyStoreEntry {
        let commit = fixture.entry.commit
        let requirement = try contentAddressed { digest in
            try PurgeRequirement(
                recordDigest: digest,
                scopeID: commit.scopeID,
                policyEpoch: commit.policyEpoch,
                policyDigest: commit.policyDigest,
                supersededGenerationID: supersededGenerationID,
                replacementGenerationID: commit.generationID,
                targetCredentialID: credentialID,
                requiredCategories: [.plaintext]
            )
        }
        let receipt = try contentAddressed { digest in
            try SignedPurgeReceipt(
                recordDigest: digest,
                requirementDigest: requirement.recordDigest,
                scopeID: requirement.scopeID,
                policyEpoch: requirement.policyEpoch,
                policyDigest: requirement.policyDigest,
                supersededGenerationID: requirement.supersededGenerationID,
                replacementGenerationID: requirement.replacementGenerationID,
                respondingCredentialID: requirement.targetCredentialID,
                coveredCategories: requirement.requiredCategories,
                status: status,
                signerCredentialID: requirement.targetCredentialID,
                signature: Data([0xA1])
            )
        }
        return try rebuiltEntry(
            fixture,
            purgeRequirements: [requirement],
            purgeReceipts: [receipt]
        )
    }

    static func rebuiltEntry(
        _ fixture: U5PolicyFixture,
        signedPolicy: SignedSecretPolicyEpoch? = nil,
        payload: SealedPayload? = nil,
        recipients: [RecipientKeyEnvelope]? = nil,
        recovery: RecoveryEnvelope? = nil,
        purgeRequirements: [PurgeRequirement] = [],
        purgeReceipts: [SignedPurgeReceipt] = [],
        generationID: SecretGenerationID? = nil,
        policyEpoch: UInt64? = nil,
        predecessorCommitDigest: SecretRecordDigest? = nil
    ) throws -> SecretPolicyStoreEntry {
        let original = fixture.entry
        let signed = signedPolicy ?? original.records.signedPolicy
        let sealed = payload ?? original.records.sealedPayload
        let recipientValues = recipients ?? original.records.recipientEnvelopes
        let recoveryValue = recovery ?? original.records.recoveryEnvelope
        let records = try SecretControlRecords(
            state: .staged,
            signedPolicy: signed,
            sealedPayload: sealed,
            recipientEnvelopes: recipientValues,
            recoveryEnvelope: recoveryValue,
            purgeRequirements: purgeRequirements,
            purgeReceipts: purgeReceipts,
            recoveryAuthorization: nil
        )
        let commit = try contentAddressed { digest in
            try SecretTransitionCommit(
                recordDigest: digest,
                scopeID: original.commit.scopeID,
                policyEpoch: policyEpoch ?? original.commit.policyEpoch,
                predecessorCommitDigest: predecessorCommitDigest
                    ?? original.commit.predecessorCommitDigest,
                policyDigest: signed.recordDigest,
                scopeSnapshotDigest: original.commit.scopeSnapshotDigest,
                generationID: generationID ?? original.commit.generationID,
                sealedPayloadDigest: sealed.recordDigest,
                recipientEnvelopeDigests: recipientValues.map(\.recordDigest),
                recoveryEnvelopeDigest: recoveryValue?.recordDigest,
                purgeRequirementDigests: purgeRequirements.map(\.recordDigest),
                purgeReceiptDigests: purgeReceipts.map(\.recordDigest),
                recoveryAuthorizationDigest: nil,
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

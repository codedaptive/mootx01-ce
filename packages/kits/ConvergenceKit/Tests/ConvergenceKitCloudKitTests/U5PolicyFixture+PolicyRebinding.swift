// U5PolicyFixture: entries whose signed policy is rebound to a wrong predecessor, a reused generation or an overflowing epoch.
@testable import ConvergenceKitCloudKitTestSupport
import CloudKit
@testable import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

extension U5PolicyFixture {
    static func entryWithWrongPredecessorPolicy(
        _ fixture: U5PolicyFixture
    ) throws -> SecretPolicyStoreEntry {
        try entryRebindingPolicy(
            fixture,
            predecessorPolicyDigest: try digest(0x44),
            generationID: fixture.entry.commit.generationID
        )
    }

    static func entryReusingGeneration(
        _ fixture: U5PolicyFixture,
        predecessor: U5PolicyFixture
    ) throws -> SecretPolicyStoreEntry {
        try entryRebindingPolicy(
            fixture,
            predecessorPolicyDigest: predecessor.entry.commit.policyDigest,
            generationID: predecessor.entry.commit.generationID
        )
    }

    static func overflowPredecessorChain(
        _ fixture: U5PolicyFixture
    ) throws -> (
        predecessor: SecretPolicyStoreEntry,
        child: SecretPolicyStoreEntry
    ) {
        let predecessor = try entryRebindingPolicy(
            fixture,
            predecessorPolicyDigest: try digest(0x45),
            generationID: SecretGenerationID(uuid(0x46)),
            policyEpoch: .max
        )
        let child = try entryRebindingPolicy(
            fixture,
            predecessorPolicyDigest: predecessor.commit.policyDigest,
            generationID: fixture.entry.commit.generationID,
            predecessorCommitDigest: predecessor.commit.recordDigest
        )
        return (predecessor, child)
    }

    private static func entryRebindingPolicy(
        _ fixture: U5PolicyFixture,
        predecessorPolicyDigest: SecretRecordDigest,
        generationID: SecretGenerationID,
        policyEpoch: UInt64? = nil,
        predecessorCommitDigest: SecretRecordDigest? = nil
    ) throws -> SecretPolicyStoreEntry {
        let old = fixture.entry.records.signedPolicy.policy
        let reboundEpoch = policyEpoch ?? old.epoch
        let policy = try SecretPolicyEpoch(
            epoch: reboundEpoch,
            predecessorPolicyDigest: predecessorPolicyDigest,
            scopeSnapshot: old.scopeSnapshot,
            generationID: generationID,
            authorizedRecipientCredentialIDs: old.authorizedRecipientCredentialIDs,
            trustedDeviceRecordDigests: old.trustedDeviceRecordDigests,
            recoveryRecipient: old.recoveryRecipient,
            signerCredentialID: old.signerCredentialID
        )
        let signed = try contentAddressed { digest in
            try SignedSecretPolicyEpoch(
                recordDigest: digest,
                policy: policy,
                signature: Data([0xA1])
            )
        }
        let oldPayload = fixture.entry.records.sealedPayload
        let payload = try contentAddressed { digest in
            try SealedPayload(
                recordDigest: digest,
                scopeID: oldPayload.scopeID,
                scopeSnapshotDigest: oldPayload.scopeSnapshotDigest,
                policyEpoch: reboundEpoch,
                policyDigest: signed.recordDigest,
                generationID: generationID,
                formatVersion: oldPayload.formatVersion,
                ciphertextBytes: oldPayload.ciphertextBytes
            )
        }
        let recipients = try fixture.entry.records.recipientEnvelopes.map { old in
            try contentAddressed { digest in
                try RecipientKeyEnvelope(
                    recordDigest: digest,
                    scopeID: old.scopeID,
                    scopeSnapshotDigest: old.scopeSnapshotDigest,
                    policyEpoch: reboundEpoch,
                    policyDigest: signed.recordDigest,
                    generationID: generationID,
                    recipientCredentialID: old.recipientCredentialID,
                    formatVersion: old.formatVersion,
                    wrappedKeyBytes: old.wrappedKeyBytes
                )
            }
        }
        let recovery = try fixture.entry.records.recoveryEnvelope.map { old in
            try contentAddressed { digest in
                try RecoveryEnvelope(
                    recordDigest: digest,
                    scopeID: old.scopeID,
                    scopeSnapshotDigest: old.scopeSnapshotDigest,
                    policyEpoch: reboundEpoch,
                    policyDigest: signed.recordDigest,
                    generationID: generationID,
                    recoveryRecipientID: old.recoveryRecipientID,
                    formatVersion: old.formatVersion,
                    wrappedKeyBytes: old.wrappedKeyBytes
                )
            }
        }
        return try rebuiltEntry(
            fixture,
            signedPolicy: signed,
            payload: payload,
            recipients: recipients,
            recovery: recovery,
            generationID: generationID,
            policyEpoch: reboundEpoch,
            predecessorCommitDigest: predecessorCommitDigest
        )
    }
}

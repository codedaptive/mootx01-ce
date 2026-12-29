import Foundation
import Testing
@testable import ConvergenceKit

// Support file past 150 lines: one fixture type whose init builds a complete staged
// transition record set; its init is a single unit that cannot be split further.

struct TransitionFixture {
    let signerCredential: TrustedDeviceCredential
    let recipientCredential: TrustedDeviceCredential
    let removedCredential: TrustedDeviceCredential
    let trustedCredentials: [TrustedDeviceCredential]
    let trustRecords: [DeviceTrustRecord]
    let records: SecretControlRecords
    let commit: SecretTransitionCommit
    let currentSnapshot: SecretControlSnapshot
    let externalFreshness: SecretBootstrapFreshnessCommitment
    let digester: TestDigesting
    let acceptedSignatures: Set<Data>

    init() throws {
        signerCredential = try transitionSignerCredential()
        recipientCredential = try fixtureCredential(
            deviceUUID: "1AAAAAAA-AAAA-AAAA-AAAA-AAAAAAAAAAAA",
            credentialUUID: "10000000-0000-0000-0000-000000000001",
            byte: 0xC0
        )
        removedCredential = try fixtureCredential(
            deviceUUID: "1BBBBBBB-BBBB-BBBB-BBBB-BBBBBBBBBBBB",
            credentialUUID: "10000000-0000-0000-0000-000000000002",
            byte: 0xD0
        )
        trustedCredentials = [
            signerCredential,
            recipientCredential,
            removedCredential,
        ]
        trustRecords = try trustedCredentials.enumerated().map { index, credential in
            try DeviceTrustRecord(
                recordDigest: digest(UInt8(0x50 + index)),
                credentialDigest: digest(UInt8(0x53 + index)),
                deviceID: credential.deviceID,
                credentialID: credential.credentialID,
                trustState: .trusted,
                effectivePolicyEpoch: 1
            )
        }
        let snapshot = try scopeSnapshot()
        let signedPolicy = try SignedSecretPolicyEpoch(
            recordDigest: digest(0x64),
            policy: policyEpoch(),
            signature: Data([0xA1])
        )
        let payload = try SealedPayload(
            recordDigest: digest(0x65),
            scopeID: scopeID,
            scopeSnapshotDigest: snapshot.snapshotDigest,
            policyEpoch: 2,
            policyDigest: signedPolicy.recordDigest,
            generationID: generationID,
            formatVersion: 1,
            ciphertextBytes: Data([0xA2])
        )
        let recipient = try RecipientKeyEnvelope(
            recordDigest: digest(0x66),
            scopeID: scopeID,
            scopeSnapshotDigest: snapshot.snapshotDigest,
            policyEpoch: 2,
            policyDigest: signedPolicy.recordDigest,
            generationID: generationID,
            recipientCredentialID: policyEpoch()
                .authorizedRecipientCredentialIDs[0],
            formatVersion: 1,
            wrappedKeyBytes: Data([0xA3])
        )
        let recovery = try RecoveryEnvelope(
            recordDigest: digest(0x67),
            scopeID: scopeID,
            scopeSnapshotDigest: snapshot.snapshotDigest,
            policyEpoch: 2,
            policyDigest: signedPolicy.recordDigest,
            generationID: generationID,
            recoveryRecipientID: try #require(
                policyEpoch().recoveryRecipient?.recoveryRecipientID
            ),
            formatVersion: 1,
            wrappedKeyBytes: Data([0xA4])
        )
        let requirement = try PurgeRequirement(
            recordDigest: digest(0x68),
            scopeID: scopeID,
            policyEpoch: 2,
            policyDigest: signedPolicy.recordDigest,
            supersededGenerationID: SecretGenerationID(
                UUID(uuidString: "30000000-0000-0000-0000-000000000099")!
            ),
            replacementGenerationID: generationID,
            targetCredentialID: removedCredential.credentialID,
            requiredCategories: [.plaintext, .searchIndex, .derivedProjection]
        )
        let receipt = try SignedPurgeReceipt(
            recordDigest: digest(0x69),
            requirementDigest: requirement.recordDigest,
            scopeID: scopeID,
            policyEpoch: 2,
            policyDigest: signedPolicy.recordDigest,
            supersededGenerationID: requirement.supersededGenerationID,
            replacementGenerationID: requirement.replacementGenerationID,
            respondingCredentialID: removedCredential.credentialID,
            coveredCategories: requirement.requiredCategories,
            status: .completed,
            signerCredentialID: removedCredential.credentialID,
            signature: Data([0xA5])
        )
        records = try SecretControlRecords(
            state: .staged,
            signedPolicy: signedPolicy,
            sealedPayload: payload,
            recipientEnvelopes: [recipient],
            recoveryEnvelope: recovery,
            purgeRequirements: [requirement],
            purgeReceipts: [receipt],
            recoveryAuthorization: nil
        )

        let previousCommit = try SecretTransitionCommit(
            recordDigest: digest(0x70),
            scopeID: scopeID,
            policyEpoch: 1,
            predecessorCommitDigest: nil,
            policyDigest: digest(0x63),
            scopeSnapshotDigest: snapshot.snapshotDigest,
            generationID: SecretGenerationID(
                UUID(uuidString: "30000000-0000-0000-0000-000000000099")!
            ),
            sealedPayloadDigest: digest(0x71),
            recipientEnvelopeDigests: [digest(0x72)],
            recoveryEnvelopeDigest: nil,
            purgeRequirementDigests: [],
            purgeReceiptDigests: [],
            recoveryAuthorizationDigest: nil,
            signerCredentialID: signerCredential.credentialID,
            signature: Data([0xA6])
        )
        let previousPolicy = try SecretPolicyEpoch(
            epoch: 1,
            predecessorPolicyDigest: nil,
            scopeSnapshot: snapshot,
            generationID: previousCommit.generationID,
            authorizedRecipientCredentialIDs: [
                recipientCredential.credentialID,
                removedCredential.credentialID,
            ],
            trustedDeviceRecordDigests: trustRecords.map(\.recordDigest),
            recoveryRecipient: nil,
            signerCredentialID: signerCredential.credentialID
        )
        let previousRecords = try SecretControlRecords(
            state: .committed,
            signedPolicy: SignedSecretPolicyEpoch(
                recordDigest: previousCommit.policyDigest,
                policy: previousPolicy,
                signature: Data([0xA0])
            ),
            sealedPayload: payload,
            recipientEnvelopes: [recipient],
            recoveryEnvelope: nil,
            purgeRequirements: [],
            purgeReceipts: [],
            recoveryAuthorization: nil
        )
        currentSnapshot = try SecretControlSnapshot(
            commit: previousCommit,
            records: previousRecords,
            trustedDeviceRecords: trustRecords
        )

        commit = try SecretTransitionCommit(
            recordDigest: digest(0x6A),
            scopeID: scopeID,
            policyEpoch: 2,
            predecessorCommitDigest: previousCommit.recordDigest,
            policyDigest: signedPolicy.recordDigest,
            scopeSnapshotDigest: snapshot.snapshotDigest,
            generationID: generationID,
            sealedPayloadDigest: payload.recordDigest,
            recipientEnvelopeDigests: [recipient.recordDigest],
            recoveryEnvelopeDigest: recovery.recordDigest,
            purgeRequirementDigests: [requirement.recordDigest],
            purgeReceiptDigests: [receipt.recordDigest],
            recoveryAuthorizationDigest: nil,
            signerCredentialID: signerCredential.credentialID,
            signature: Data([0xA7])
        )
        externalFreshness = try SecretBootstrapFreshnessCommitment(
            scopeID: scopeID,
            latestPolicyEpoch: 2,
            headCommitDigest: commit.recordDigest,
            policyDigest: commit.policyDigest
        )
        acceptedSignatures = [
            signedPolicy.signature,
            receipt.signature,
            commit.signature,
        ]
        digester = TestDigesting(
            mappings: [
                try snapshot.canonicalBytes(): snapshot.snapshotDigest,
                try signerCredential.canonicalBytes(): try digest(0x53),
                try recipientCredential.canonicalBytes(): try digest(0x54),
                try removedCredential.canonicalBytes(): try digest(0x55),
                try trustRecords[0].canonicalBytes(): trustRecords[0].recordDigest,
                try trustRecords[1].canonicalBytes(): trustRecords[1].recordDigest,
                try trustRecords[2].canonicalBytes(): trustRecords[2].recordDigest,
                try signedPolicy.canonicalBytes(): signedPolicy.recordDigest,
                try payload.canonicalBytes(): payload.recordDigest,
                try recipient.canonicalBytes(): recipient.recordDigest,
                try recovery.canonicalBytes(): recovery.recordDigest,
                try requirement.canonicalBytes(): requirement.recordDigest,
                try receipt.canonicalBytes(): receipt.recordDigest,
                try commit.canonicalBytes(): commit.recordDigest,
            ]
        )
    }
}

// U5PolicyFixture: one content-addressed SecretSync policy graph per call. Over 150 lines: make() builds the whole graph in one function.
@testable import ConvergenceKitCloudKitTestSupport
import CloudKit
@testable import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

struct U5PolicyFixture: Sendable {
    let entry: SecretPolicyStoreEntry
    let snapshot: SecretControlSnapshot
    let credentials: [TrustedDeviceCredential]

    static let digester = U5DeterministicDigester()
    static let scopeID = SecretScopeID(uuid(0x11))
    static let credentialID = DeviceCredentialID(uuid(0x12))
    static let deviceID = TrustedDeviceID(uuid(0x13))

    static func make(
        previous: U5PolicyFixture? = nil,
        generationByte: UInt8 = 0x31
    ) throws -> U5PolicyFixture {
        let epoch = (previous?.entry.commit.policyEpoch ?? 0) + 1
        let generationID = SecretGenerationID(uuid(generationByte))
        let signingKey = try SigningPublicKeyDescriptor(
            algorithmIdentifier: "P256",
            keyIdentifier: Data([0x21]),
            publicKeyBytes: Data([0x22])
        )
        let agreementKey = try KeyAgreementPublicKeyDescriptor(
            algorithmIdentifier: "P256-KA",
            keyIdentifier: Data([0x23]),
            publicKeyBytes: Data([0x24])
        )
        let proof = try DeviceCredentialEnrollmentProof(
            challengeID: uuid(0x14),
            challengeBytes: Data([0x25]),
            signingProofBytes: Data([0x26]),
            keyAgreementProofBytes: Data([0x27]),
            provenance: .trustedDevice(
                try TrustedDeviceEnrollmentAuthority(
                    credentialID: DeviceCredentialID(uuid(0x15)),
                    signature: Data([0xA1])
                )
            )
        )
        let credential = try TrustedDeviceCredential(
            deviceID: deviceID,
            credentialID: credentialID,
            credentialVersion: 1,
            status: .active,
            signingPublicKey: signingKey,
            keyAgreementPublicKey: agreementKey,
            enrollmentProof: proof
        )
        let credentialDigest = try digester.digest(
            canonicalBytes: credential.canonicalBytes()
        )
        let trustRecord = try contentAddressed { digest in
            try DeviceTrustRecord(
                recordDigest: digest,
                credentialDigest: credentialDigest,
                deviceID: deviceID,
                credentialID: credentialID,
                trustState: .trusted,
                effectivePolicyEpoch: epoch
            )
        }
        let scope = try contentAddressed { digest in
            try SecretScopeSnapshot(
                scopeID: scopeID,
                rootRecordID: uuid(0x16),
                memberRecordIDs: [uuid(0x16), uuid(0x17)],
                snapshotDigest: digest
            )
        }
        let recoveryDescriptor = try RecoveryRecipientDescriptor(
            recoveryRecipientID: uuid(0x18),
            keyAgreementPublicKey: try KeyAgreementPublicKeyDescriptor(
                algorithmIdentifier: RecoveryRecipientDescriptor
                    .agreementAlgorithmIdentifier,
                keyIdentifier: Data([0x28]),
                publicKeyBytes: Data([0x04])
                    + Data(repeating: 0x29, count: 64)
            ),
            authorizationSigningPublicKey: try SigningPublicKeyDescriptor(
                algorithmIdentifier: RecoveryRecipientDescriptor
                    .authorizationSigningAlgorithmIdentifier,
                keyIdentifier: Data([0x2A]),
                publicKeyBytes: Data([0x04])
                    + Data(repeating: 0x2B, count: 64)
            )
        )
        let policy = try SecretPolicyEpoch(
            epoch: epoch,
            predecessorPolicyDigest: previous?.entry.commit.policyDigest,
            scopeSnapshot: scope,
            generationID: generationID,
            authorizedRecipientCredentialIDs: [credentialID],
            trustedDeviceRecordDigests: [trustRecord.recordDigest],
            recoveryRecipient: recoveryDescriptor,
            signerCredentialID: credentialID
        )
        let signedPolicy = try contentAddressed { digest in
            try SignedSecretPolicyEpoch(
                recordDigest: digest,
                policy: policy,
                signature: Data([0xA1])
            )
        }
        let payload = try contentAddressed { digest in
            try SealedPayload(
                recordDigest: digest,
                scopeID: scopeID,
                scopeSnapshotDigest: scope.snapshotDigest,
                policyEpoch: epoch,
                policyDigest: signedPolicy.recordDigest,
                generationID: generationID,
                formatVersion: 1,
                ciphertextBytes: Data([0x30, generationByte])
            )
        }
        let recipient = try contentAddressed { digest in
            try RecipientKeyEnvelope(
                recordDigest: digest,
                scopeID: scopeID,
                scopeSnapshotDigest: scope.snapshotDigest,
                policyEpoch: epoch,
                policyDigest: signedPolicy.recordDigest,
                generationID: generationID,
                recipientCredentialID: credentialID,
                formatVersion: 1,
                wrappedKeyBytes: Data([0x32, generationByte])
            )
        }
        let recovery = try contentAddressed { digest in
            try RecoveryEnvelope(
                recordDigest: digest,
                scopeID: scopeID,
                scopeSnapshotDigest: scope.snapshotDigest,
                policyEpoch: epoch,
                policyDigest: signedPolicy.recordDigest,
                generationID: generationID,
                recoveryRecipientID: recoveryDescriptor.recoveryRecipientID,
                formatVersion: 1,
                wrappedKeyBytes: Data([0x33, generationByte])
            )
        }
        let records = try SecretControlRecords(
            state: .staged,
            signedPolicy: signedPolicy,
            sealedPayload: payload,
            recipientEnvelopes: [recipient],
            recoveryEnvelope: recovery,
            purgeRequirements: [],
            purgeReceipts: [],
            recoveryAuthorization: nil
        )
        let commit = try contentAddressed { digest in
            try SecretTransitionCommit(
                recordDigest: digest,
                scopeID: scopeID,
                policyEpoch: epoch,
                predecessorCommitDigest: previous?.entry.commit.recordDigest,
                policyDigest: signedPolicy.recordDigest,
                scopeSnapshotDigest: scope.snapshotDigest,
                generationID: generationID,
                sealedPayloadDigest: payload.recordDigest,
                recipientEnvelopeDigests: [recipient.recordDigest],
                recoveryEnvelopeDigest: recovery.recordDigest,
                purgeRequirementDigests: [],
                purgeReceiptDigests: [],
                recoveryAuthorizationDigest: nil,
                signerCredentialID: credentialID,
                signature: Data([0xA1])
            )
        }
        let external = try SecretBootstrapFreshnessCommitment(
            scopeID: scopeID,
            latestPolicyEpoch: epoch,
            headCommitDigest: commit.recordDigest,
            policyDigest: signedPolicy.recordDigest
        )
        let snapshot = try SecretPolicyValidator.validateTransition(
            currentSnapshot: previous?.snapshot,
            stagedRecords: records,
            commit: commit,
            trustedCredentials: [credential],
            trustedDeviceRecords: [trustRecord],
            knownCompetingChildDigests: [],
            externalFreshness: external,
            digester: digester,
            signatureVerifier: U5ExactSignatureVerifier()
        )
        return try U5PolicyFixture(
            entry: SecretPolicyStoreEntry(
                commit: commit,
                records: records,
                credentials: [credential],
                trustRecords: [trustRecord],
                digester: digester
            ),
            snapshot: snapshot,
            credentials: [credential]
        )
    }

    static func uuid(_ byte: UInt8) -> UUID {
        UUID(uuid: (
            byte, byte, byte, byte, byte, byte, byte, byte,
            byte, byte, byte, byte, byte, byte, byte, byte
        ))
    }

    static func contentAddressed<T: SecretSyncCanonicalEncodable>(
        _ build: (SecretRecordDigest) throws -> T
    ) throws -> T {
        let provisional = try build(try digest(0))
        let computed = try digester.digest(canonicalBytes: provisional.canonicalBytes())
        return try build(computed)
    }

    static func digest(_ byte: UInt8) throws -> SecretRecordDigest {
        try SecretRecordDigest(bytes: Data(repeating: byte, count: 32))
    }
}

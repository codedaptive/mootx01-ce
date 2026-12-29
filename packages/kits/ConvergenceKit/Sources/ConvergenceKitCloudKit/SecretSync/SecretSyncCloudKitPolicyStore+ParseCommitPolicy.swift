// Canonical parsers for transition commits, signed policies and scope
// snapshots, and the shared round-trip check.

import CloudKit
import ConvergenceKit
import Foundation

// MARK: - Canonical parsers

extension SecretSyncCloudKitPolicyStore {
    func parseTransitionCommit(
        _ value: SecretSyncCloudKitImmutableRecord
    ) throws -> SecretTransitionCommit {
        let fields = try U5CanonicalFields(
            value.canonicalBytes,
            domain: .secretTransitionCommit,
            required: [1, 2, 4, 5, 6, 7, 8, 10, 11, 12, 14],
            optional: [3, 9, 13]
        )
        let parsed = try SecretTransitionCommit(
            recordDigest: value.digest,
            scopeID: SecretScopeID(fields.uuid(1)),
            policyEpoch: fields.uint64(2),
            predecessorCommitDigest: fields.optionalDigest(3),
            policyDigest: fields.digest(4),
            scopeSnapshotDigest: fields.digest(5),
            generationID: SecretGenerationID(fields.uuid(6)),
            sealedPayloadDigest: fields.digest(7),
            recipientEnvelopeDigests: fields.digestSequence(8),
            recoveryEnvelopeDigest: fields.optionalDigest(9),
            purgeRequirementDigests: fields.digestSequence(10),
            purgeReceiptDigests: fields.digestSequence(11),
            recoveryAuthorizationDigest: fields.optionalDigest(13),
            signerCredentialID: DeviceCredentialID(fields.uuid(12)),
            signature: fields.data(14)
        )
        try requireRoundTrip(parsed, equals: value.canonicalBytes)
        return parsed
    }

    func parseSignedPolicy(
        _ value: SecretSyncCloudKitImmutableRecord
    ) throws -> SignedSecretPolicyEpoch {
        let fields = try U5CanonicalFields(
            value.canonicalBytes,
            domain: .signedSecretPolicyEpoch,
            required: [1, 2]
        )
        let parsed = try SignedSecretPolicyEpoch(
            recordDigest: value.digest,
            policy: parsePolicy(fields.data(1)),
            signature: fields.data(2)
        )
        try requireRoundTrip(parsed, equals: value.canonicalBytes)
        return parsed
    }

    private func parsePolicy(_ bytes: Data) throws -> SecretPolicyEpoch {
        let fields = try U5CanonicalFields(
            bytes,
            domain: .secretPolicyEpoch,
            required: [1, 2, 4, 5, 6, 7, 8, 10],
            optional: [3, 9]
        )
        let snapshotBytes = try fields.data(4)
        let snapshot = try parseScopeSnapshot(
            bytes: snapshotBytes,
            digest: fields.digest(5)
        )
        let recovery: RecoveryRecipientDescriptor?
        if let bytes = fields.optionalData(9) {
            let values = try U5CanonicalFields.sequence(bytes)
            guard values.count == 7 else { throw U5CanonicalError.invalid }
            recovery = try RecoveryRecipientDescriptor(
                recoveryRecipientID: try U5CanonicalFields.uuid(values[0]),
                keyAgreementPublicKey: try KeyAgreementPublicKeyDescriptor(
                    algorithmIdentifier: try U5CanonicalFields.string(values[1]),
                    keyIdentifier: values[2],
                    publicKeyBytes: values[3]
                ),
                authorizationSigningPublicKey: try SigningPublicKeyDescriptor(
                    algorithmIdentifier: try U5CanonicalFields.string(values[4]),
                    keyIdentifier: values[5],
                    publicKeyBytes: values[6]
                )
            )
        } else {
            recovery = nil
        }
        let parsed = try SecretPolicyEpoch(
            schemaVersion: fields.uint16(1),
            epoch: fields.uint64(2),
            predecessorPolicyDigest: fields.optionalDigest(3),
            scopeSnapshot: snapshot,
            generationID: SecretGenerationID(fields.uuid(6)),
            authorizedRecipientCredentialIDs: try fields.uuidSequence(7)
                .map { DeviceCredentialID($0) },
            trustedDeviceRecordDigests: fields.digestSequence(8),
            recoveryRecipient: recovery,
            signerCredentialID: DeviceCredentialID(fields.uuid(10))
        )
        try requireRoundTrip(parsed, equals: bytes)
        return parsed
    }

    func parseScopeSnapshot(
        _ value: SecretSyncCloudKitImmutableRecord
    ) throws -> SecretScopeSnapshot {
        try parseScopeSnapshot(
            bytes: value.canonicalBytes,
            digest: value.digest
        )
    }

    private func parseScopeSnapshot(
        bytes: Data,
        digest: SecretRecordDigest
    ) throws -> SecretScopeSnapshot {
        let fields = try U5CanonicalFields(
            bytes,
            domain: .secretScopeSnapshot,
            required: [1, 2, 3]
        )
        let parsed = try SecretScopeSnapshot(
            scopeID: SecretScopeID(fields.uuid(1)),
            rootRecordID: fields.uuid(2),
            memberRecordIDs: fields.uuidSequence(3),
            snapshotDigest: digest
        )
        try requireRoundTrip(parsed, equals: bytes)
        return parsed
    }

    func requireRoundTrip<T: SecretSyncCanonicalEncodable>(
        _ value: T,
        equals bytes: Data
    ) throws {
        guard try value.canonicalBytes() == bytes else {
            throw SecretSyncCloudKitPolicyStoreError.invalidCanonicalRecord
        }
    }
}

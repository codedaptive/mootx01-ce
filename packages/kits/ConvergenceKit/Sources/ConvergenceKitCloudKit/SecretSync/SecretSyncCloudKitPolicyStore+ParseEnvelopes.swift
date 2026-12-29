// Canonical parsers for sealed payloads, key envelopes and purge records.

import CloudKit
import ConvergenceKit
import Foundation

extension SecretSyncCloudKitPolicyStore {
    func parseSealedPayload(
        _ value: SecretSyncCloudKitImmutableRecord
    ) throws -> SealedPayload {
        let fields = try U5CanonicalFields.bound(value, domain: .sealedPayload)
        let parsed = try SealedPayload(
            recordDigest: value.digest,
            scopeID: SecretScopeID(fields.uuid(1)),
            scopeSnapshotDigest: fields.digest(2),
            policyEpoch: fields.uint64(3),
            policyDigest: fields.digest(4),
            generationID: SecretGenerationID(fields.uuid(5)),
            formatVersion: fields.uint16(6),
            ciphertextBytes: fields.data(7)
        )
        try requireRoundTrip(parsed, equals: value.canonicalBytes)
        return parsed
    }

    func parseRecipientEnvelope(
        _ value: SecretSyncCloudKitImmutableRecord
    ) throws -> RecipientKeyEnvelope {
        let fields = try U5CanonicalFields(
            value.canonicalBytes,
            domain: .recipientKeyEnvelope,
            required: Array(1...8).map(UInt16.init)
        )
        let parsed = try RecipientKeyEnvelope(
            recordDigest: value.digest,
            scopeID: SecretScopeID(fields.uuid(1)),
            scopeSnapshotDigest: fields.digest(2),
            policyEpoch: fields.uint64(3),
            policyDigest: fields.digest(4),
            generationID: SecretGenerationID(fields.uuid(5)),
            recipientCredentialID: DeviceCredentialID(fields.uuid(7)),
            formatVersion: fields.uint16(6),
            wrappedKeyBytes: fields.data(8)
        )
        try requireRoundTrip(parsed, equals: value.canonicalBytes)
        return parsed
    }

    func parseRecoveryEnvelope(
        _ value: SecretSyncCloudKitImmutableRecord
    ) throws -> RecoveryEnvelope {
        let fields = try U5CanonicalFields(
            value.canonicalBytes,
            domain: .recoveryEnvelope,
            required: Array(1...9).map(UInt16.init)
        )
        guard try fields.string(8) == RecoveryEnvelopeUsage.breakGlassRecoveryOnly.rawValue else {
            throw U5CanonicalError.invalid
        }
        let parsed = try RecoveryEnvelope(
            recordDigest: value.digest,
            scopeID: SecretScopeID(fields.uuid(1)),
            scopeSnapshotDigest: fields.digest(2),
            policyEpoch: fields.uint64(3),
            policyDigest: fields.digest(4),
            generationID: SecretGenerationID(fields.uuid(5)),
            recoveryRecipientID: fields.uuid(7),
            formatVersion: fields.uint16(6),
            wrappedKeyBytes: fields.data(9)
        )
        try requireRoundTrip(parsed, equals: value.canonicalBytes)
        return parsed
    }

    func parsePurgeRequirement(
        _ value: SecretSyncCloudKitImmutableRecord
    ) throws -> PurgeRequirement {
        let fields = try U5CanonicalFields(
            value.canonicalBytes,
            domain: .purgeRequirement,
            required: Array(1...7).map(UInt16.init)
        )
        let parsed = try PurgeRequirement(
            recordDigest: value.digest,
            scopeID: SecretScopeID(fields.uuid(1)),
            policyEpoch: fields.uint64(2),
            policyDigest: fields.digest(3),
            supersededGenerationID: SecretGenerationID(fields.uuid(4)),
            replacementGenerationID: SecretGenerationID(fields.uuid(5)),
            targetCredentialID: DeviceCredentialID(fields.uuid(6)),
            requiredCategories: try fields.stringSequence(7).map {
                guard let value = PurgeArtifactCategory(rawValue: $0) else {
                    throw U5CanonicalError.invalid
                }
                return value
            }
        )
        try requireRoundTrip(parsed, equals: value.canonicalBytes)
        return parsed
    }

    func parsePurgeReceipt(
        _ value: SecretSyncCloudKitImmutableRecord
    ) throws -> SignedPurgeReceipt {
        let fields = try U5CanonicalFields(
            value.canonicalBytes,
            domain: .purgeReceipt,
            required: Array(1...11).map(UInt16.init)
        )
        guard let status = PurgeReceiptStatus(rawValue: try fields.string(9)) else {
            throw U5CanonicalError.invalid
        }
        let parsed = try SignedPurgeReceipt(
            recordDigest: value.digest,
            requirementDigest: fields.digest(1),
            scopeID: SecretScopeID(fields.uuid(2)),
            policyEpoch: fields.uint64(3),
            policyDigest: fields.digest(4),
            supersededGenerationID: SecretGenerationID(fields.uuid(5)),
            replacementGenerationID: SecretGenerationID(fields.uuid(6)),
            respondingCredentialID: DeviceCredentialID(fields.uuid(7)),
            coveredCategories: try fields.stringSequence(8).map {
                guard let value = PurgeArtifactCategory(rawValue: $0) else {
                    throw U5CanonicalError.invalid
                }
                return value
            },
            status: status,
            signerCredentialID: DeviceCredentialID(fields.uuid(10)),
            signature: fields.data(11)
        )
        try requireRoundTrip(parsed, equals: value.canonicalBytes)
        return parsed
    }
}

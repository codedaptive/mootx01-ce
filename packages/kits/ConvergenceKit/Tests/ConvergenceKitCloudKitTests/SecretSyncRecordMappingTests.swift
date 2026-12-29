// SecretSync CloudKit record mapping tests: round trip, vocabulary, malformed records, plaintext fields, scope head.
import CloudKit
import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

@Suite("SecretSync CloudKit record mapping")
struct SecretSyncRecordMappingTests {
    @Test("fixed immutable registry round-trips canonical bytes and digests")
    func immutableRegistryRoundTrips() throws {
        let digester = U4TestDigester()

        for recordType in SecretSyncCloudKitRecordType.allCases where recordType != .scopeHead {
            let canonicalBytes = try U4CanonicalFixture.bytes(for: recordType)
            let digest = try digester.digest(canonicalBytes: canonicalBytes)
            let value = try SecretSyncCloudKitImmutableRecord(
                type: recordType,
                digest: digest,
                canonicalBytes: canonicalBytes,
                digester: digester
            )

            let record = try CKRecordMapping.secretSyncRecord(value)
            let decoded = try CKRecordMapping.decodeSecretSyncImmutableRecord(
                record,
                digester: digester
            )

            #expect(decoded == value)
            #expect(record.recordType == recordType.rawValue)
            #expect(Set(record.allKeys()) == ["ss_canonical_bytes", "ss_record_digest"])
            #expect(record.encryptedValues.allKeys().isEmpty)
            #expect(record.recordID.zoneID == SecretSyncCloudKitZones.zoneID(for: recordType))
        }
    }

    @Test("registry contains only the frozen v1 record vocabulary")
    func fixedRecordVocabulary() {
        #expect(Set(SecretSyncCloudKitRecordType.allCases.map(\.rawValue)) == [
            "SSDeviceCredentialV1",
            "SSDeviceEnrollmentProofV1",
            "SSDeviceTrustRecordV1",
            "SSScopeSnapshotV1",
            "SSPolicyEpochV1",
            "SSSignedPolicyEpochV1",
            "SSRecipientEnvelopeV1",
            "SSRecoveryEnvelopeV1",
            "SSFullLossRecoveryAuthorizationV1",
            "SSPurgeRequirementV1",
            "SSPurgeReceiptV1",
            "SSTransitionCommitV1",
            "SSControlRecordsV1",
            "SSFreshnessCommitmentV1",
            "SSScopeHeadV1",
            "SSSealedPayloadV1",
        ])
    }

    @Test("digest, domain, field schema, and record name fail closed")
    func malformedImmutableRecordsFailClosed() throws {
        let digester = U4TestDigester()
        let canonicalBytes = try U4CanonicalFixture.bytes(for: .deviceTrustRecord)
        let digest = try digester.digest(canonicalBytes: canonicalBytes)
        let value = try SecretSyncCloudKitImmutableRecord(
            type: .deviceTrustRecord,
            digest: digest,
            canonicalBytes: canonicalBytes,
            digester: digester
        )

        let alteredBytes = try U4CanonicalFixture.bytes(
            for: .deviceTrustRecord,
            replacing: SecretSyncCanonicalField(tag: 1, value: Data(repeating: 0xEE, count: 32))
        )
        #expect(throws: SecretSyncCloudKitError.digestMismatch) {
            _ = try SecretSyncCloudKitImmutableRecord(
                type: .deviceTrustRecord,
                digest: digest,
                canonicalBytes: alteredBytes,
                digester: digester
            )
        }

        let wrongDomain = try SecretSyncCanonicalEncoding.encode(
            domain: .sealedPayload,
            fields: U4CanonicalFixture.fields(for: .sealedPayload)
        )
        #expect(throws: SecretSyncCloudKitError.canonicalSchemaViolation) {
            _ = try SecretSyncCloudKitImmutableRecord(
                type: .deviceTrustRecord,
                digest: try digester.digest(canonicalBytes: wrongDomain),
                canonicalBytes: wrongDomain,
                digester: digester
            )
        }

        #expect(throws: SecretSyncCloudKitError.digestComputationFailed) {
            _ = try SecretSyncCloudKitImmutableRecord(
                type: .deviceTrustRecord,
                digest: digest,
                canonicalBytes: canonicalBytes,
                digester: U4ThrowingDigester()
            )
        }

        let unknownTagBytes = try SecretSyncCanonicalEncoding.encode(
            domain: .deviceTrustRecord,
            fields: U4CanonicalFixture.fields(for: .deviceTrustRecord)
                + [SecretSyncCanonicalField(tag: 99, value: Data([0x01]))]
        )
        #expect(throws: SecretSyncCloudKitError.canonicalSchemaViolation) {
            _ = try SecretSyncCloudKitImmutableRecord(
                type: .deviceTrustRecord,
                digest: try digester.digest(canonicalBytes: unknownTagBytes),
                canonicalBytes: unknownTagBytes,
                digester: digester
            )
        }

        let record = try CKRecordMapping.secretSyncRecord(value)
        let wrongID = CKRecord.ID(
            recordName: record.recordID.recordName + "ff",
            zoneID: record.recordID.zoneID
        )
        let wrongName = CKRecord(recordType: record.recordType, recordID: wrongID)
        for key in record.allKeys() {
            wrongName[key] = record[key]
        }
        #expect(throws: SecretSyncCloudKitError.invalidRecordIdentity) {
            _ = try CKRecordMapping.decodeSecretSyncImmutableRecord(
                wrongName,
                digester: digester
            )
        }
    }

    @Test("plaintext, key, label, and encrypted-channel fields are rejected")
    func plaintextMetadataIsRejected() throws {
        let digester = U4TestDigester()
        let canonicalBytes = try U4CanonicalFixture.bytes(for: .sealedPayload)
        let value = try SecretSyncCloudKitImmutableRecord(
            type: .sealedPayload,
            digest: digester.digest(canonicalBytes: canonicalBytes),
            canonicalBytes: canonicalBytes,
            digester: digester
        )
        let forbiddenKeys = [
            "title", "path", "content", "human_device_name", "privacy_label",
            "authorization_explanation", "private_key", "raw_key", "recovery_phrase",
        ]

        for forbiddenKey in forbiddenKeys {
            let record = try CKRecordMapping.secretSyncRecord(value)
            record[forbiddenKey] = Data([0x01]) as NSData
            #expect(throws: SecretSyncCloudKitError.invalidFieldSchema) {
                _ = try CKRecordMapping.decodeSecretSyncImmutableRecord(
                    record,
                    digester: digester
                )
            }
        }

        let encryptedFieldRecord = try CKRecordMapping.secretSyncRecord(value)
        // CloudKit itself aborts when one key is written to both channels, so
        // use a distinct encrypted key to prove the mapper rejects the entire
        // encrypted channel without invoking that framework precondition.
        encryptedFieldRecord.encryptedValues["ss_encrypted_shadow"] = Data([0x01]) as NSData
        #expect(throws: SecretSyncCloudKitError.invalidFieldSchema) {
            _ = try CKRecordMapping.decodeSecretSyncImmutableRecord(
                encryptedFieldRecord,
                digester: digester
            )
        }
    }

    @Test("scope head is the sole mutable mapping and update preserves the fetched object")
    func scopeHeadUpdatePreservesSystemFields() throws {
        let scopeID = SecretScopeID(U4CanonicalFixture.uuid(0x61))
        let first = try SecretSyncCloudKitScopeHead(
            scopeID: scopeID,
            policyEpoch: 1,
            headCommitDigest: U4CanonicalFixture.digest(0x62),
            policyDigest: U4CanonicalFixture.digest(0x63)
        )
        let next = try SecretSyncCloudKitScopeHead(
            scopeID: scopeID,
            policyEpoch: 2,
            headCommitDigest: U4CanonicalFixture.digest(0x64),
            policyDigest: U4CanonicalFixture.digest(0x65)
        )
        let fetched = try CKRecordMapping.secretSyncScopeHeadRecord(first)
        let identity = ObjectIdentifier(fetched)

        let updated = try CKRecordMapping.applyingSecretSyncScopeHead(next, to: fetched)

        #expect(ObjectIdentifier(updated) == identity)
        #expect(try CKRecordMapping.decodeSecretSyncScopeHead(updated) == next)
        #expect(Set(updated.allKeys()) == [
            "ss_scope_id", "ss_policy_epoch", "ss_head_commit_digest", "ss_policy_digest",
        ])
        #expect(updated.recordType == SecretSyncCloudKitRecordType.scopeHead.rawValue)
    }
}

private struct U4ThrowingDigester: SecretSyncDigesting {
    private enum Failure: Error { case scripted }

    func digest(canonicalBytes _: Data) throws -> SecretRecordDigest {
        throw Failure.scripted
    }
}

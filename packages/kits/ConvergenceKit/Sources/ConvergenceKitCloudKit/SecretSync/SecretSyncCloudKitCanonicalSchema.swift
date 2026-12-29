// SecretSyncCloudKitCanonicalSchema.swift
//
// Exact canonical field schema check for each immutable SecretSync record
// type. Field checks are in +FieldChecks, sequence checks in +SequenceChecks.

import ConvergenceKit
import Foundation

enum SecretSyncCloudKitCanonicalSchema {
    static func validate(
        _ document: SecretSyncCanonicalDocument,
        as type: SecretSyncCloudKitRecordType
    ) throws {
        guard document.domain == type.canonicalDomain else { try fail() }
        let fields = Dictionary(uniqueKeysWithValues: document.fields.map { ($0.tag, $0.value) })

        switch type {
        case .deviceCredential:
            try tags(fields, required: Array(1...11).map(UInt16.init), optional: [12])
            try uuid(fields[1]); try uuid(fields[2]); try positiveU16(fields[3])
            try oneOf(fields[4], ["active", "revoked"])
            try algorithm(fields[5]); try opaque(fields[6]); try opaque(fields[7])
            try algorithm(fields[8]); try opaque(fields[9]); try opaque(fields[10])
            try nested(fields[11], domain: .deviceEnrollmentProof, as: .deviceEnrollmentProof)
            guard fields[6] != fields[9], fields[7] != fields[10] else { try fail() }
            let enrollment = try SecretSyncCanonicalEncoding.decode(
                try required(fields[11]),
                expectedDomain: .deviceEnrollmentProof
            )
            let enrollmentTags = Set(enrollment.fields.map(\.tag))
            if enrollmentTags == Set([1, 2, 3, 4, 5]) {
                try opaque(fields[12])
                guard enrollment.fields.first(where: { $0.tag == 5 })?.value != fields[2]
                else { try fail() }
            } else {
                guard enrollmentTags == Set([1, 2, 3, 4, 6, 7]), fields[12] == nil
                else { try fail() }
            }
        case .deviceEnrollmentProof:
            let fieldTags = Set(fields.keys)
            guard fieldTags == Set([1, 2, 3, 4, 5])
                    || fieldTags == Set([1, 2, 3, 4, 6, 7])
            else { try fail() }
            try uuid(fields[1]); try opaque(fields[2]); try opaque(fields[3]); try opaque(fields[4])
            if fields[5] != nil { try uuid(fields[5]) }
            if fields[6] != nil { try uuid(fields[6]); try uuid(fields[7]) }
        case .deviceTrustRecord:
            try tags(fields, required: 1...5)
            try digest(fields[1]); try uuid(fields[2]); try uuid(fields[3])
            try oneOf(fields[4], ["pendingEnrollment", "trusted", "revoked"])
            try positiveU64(fields[5])
        case .scopeSnapshot:
            try tags(fields, required: 1...3)
            try uuid(fields[1]); try uuid(fields[2]); _ = try uuidSequence(fields[3])
        case .policyEpoch:
            try tags(fields, required: [1, 2, 4, 5, 6, 7, 8, 10], optional: [3, 9])
            guard try u16Value(fields[1]) == SecretSyncCanonicalEncoding.schemaVersion else {
                try fail()
            }
            let epoch = try positiveU64(fields[2])
            try validatePredecessor(epoch: epoch, predecessor: fields[3])
            try nested(fields[4], domain: .secretScopeSnapshot, as: .scopeSnapshot)
            try digest(fields[5]); try uuid(fields[6]); let recipients = try uuidSequence(fields[7])
            try digestSequence(fields[8])
            if let recovery = fields[9] {
                let recoveryID = try recoveryDescriptor(recovery)
                guard !recipients.contains(recoveryID) else { try fail() }
            }
            try uuid(fields[10])
        case .signedPolicyEpoch:
            try tags(fields, required: 1...2)
            try nested(fields[1], domain: .secretPolicyEpoch, as: .policyEpoch)
            try opaque(fields[2])
        case .recipientEnvelope:
            try boundRecord(fields, lastTag: 8)
            try uuid(fields[7]); try opaque(fields[8])
        case .recoveryEnvelope:
            try boundRecord(fields, lastTag: 9)
            try uuid(fields[7]); try exact(fields[8], "breakGlassRecoveryOnly")
            try opaque(fields[9])
        case .fullLossRecoveryAuthorization:
            try tags(fields, required: 1...2)
            try opaque(fields[1]); try opaque(fields[2])
            let canonicalBytes = try SecretSyncCanonicalEncoding.encode(
                domain: .fullLossRecoveryAuthorization,
                fields: document.fields.map {
                    SecretSyncCanonicalField(tag: $0.tag, value: $0.value)
                }
            )
            _ = try FullLossRecoveryAuthorization(
                recordDigest: SecretRecordDigest(
                    bytes: Data(repeating: 0, count: SecretRecordDigest.byteCount)
                ),
                canonicalBytes: canonicalBytes
            )
        case .purgeRequirement:
            try tags(fields, required: 1...7)
            try uuid(fields[1]); try positiveU64(fields[2]); try digest(fields[3])
            try uuid(fields[4]); try uuid(fields[5]); try uuid(fields[6])
            try purgeCategorySequence(fields[7])
        case .purgeReceipt:
            try tags(fields, required: 1...11)
            try digest(fields[1]); try uuid(fields[2]); try positiveU64(fields[3]); try digest(fields[4])
            try uuid(fields[5]); try uuid(fields[6]); try uuid(fields[7])
            try purgeCategorySequence(fields[8])
            try oneOf(fields[9], ["completed", "partial", "failed"])
            try uuid(fields[10]); try opaque(fields[11])
        case .transitionCommit:
            try tags(fields, required: [1, 2, 4, 5, 6, 7, 8, 10, 11, 12, 14], optional: [3, 9, 13])
            try uuid(fields[1]); let epoch = try positiveU64(fields[2])
            try validatePredecessor(epoch: epoch, predecessor: fields[3])
            try digest(fields[4]); try digest(fields[5]); try uuid(fields[6]); try digest(fields[7])
            try digestSequence(fields[8]); if fields[9] != nil { try digest(fields[9]) }
            try digestSequence(fields[10], allowEmpty: true)
            try digestSequence(fields[11], allowEmpty: true)
            if fields[13] != nil { try digest(fields[13]) }
            try uuid(fields[12]); try opaque(fields[14])
        case .controlRecords:
            try tags(fields, required: [1, 2, 3, 4, 6, 7], optional: [5, 8])
            try oneOf(fields[1], ["staged", "committed", "rejected"])
            try digest(fields[2]); try digest(fields[3]); try digestSequence(fields[4])
            if fields[5] != nil { try digest(fields[5]) }
            try digestSequence(fields[6], allowEmpty: true)
            try digestSequence(fields[7], allowEmpty: true)
            if fields[8] != nil { try digest(fields[8]) }
        case .freshnessCommitment:
            try tags(fields, required: 1...4)
            try uuid(fields[1]); try positiveU64(fields[2]); try digest(fields[3]); try digest(fields[4])
        case .sealedPayload:
            try boundRecord(fields, lastTag: 7)
            try opaque(fields[7])
        case .scopeHead:
            try fail()
        }
    }
}

// U4CanonicalFixture: canonical field sets for every SecretSync record type. Over 150 lines: one field table per record type.
import CloudKit
import ConvergenceKit
import Foundation
import Testing
@testable import ConvergenceKitCloudKit

enum U4CanonicalFixture {
    static func bytes(
        for type: SecretSyncCloudKitRecordType,
        replacing replacement: SecretSyncCanonicalField? = nil
    ) throws -> Data {
        var values = fields(for: type)
        if let replacement,
           let index = values.firstIndex(where: { $0.tag == replacement.tag }) {
            values[index] = replacement
        }
        return try SecretSyncCanonicalEncoding.encode(
            domain: try #require(type.canonicalDomain),
            fields: values
        )
    }

    static func fields(for type: SecretSyncCloudKitRecordType) -> [SecretSyncCanonicalField] {
        let d1 = try! digest(0x11).bytes
        let d2 = try! digest(0x12).bytes
        let id1 = uuidBytes(0x21)
        let id2 = uuidBytes(0x22)
        let id3 = uuidBytes(0x23)
        let enrollment = try! SecretSyncCanonicalEncoding.encode(
            domain: .deviceEnrollmentProof,
            fields: [
                .init(tag: 1, value: id1), .init(tag: 2, value: Data([0x01])),
                .init(tag: 3, value: Data([0x02])), .init(tag: 4, value: Data([0x03])),
                .init(tag: 5, value: id3),
            ]
        )
        let scope = try! SecretSyncCanonicalEncoding.encode(
            domain: .secretScopeSnapshot,
            fields: [
                .init(tag: 1, value: id1), .init(tag: 2, value: id2),
                .init(tag: 3, value: sequence([id2])),
            ]
        )
        let policy = try! SecretSyncCanonicalEncoding.encode(
            domain: .secretPolicyEpoch,
            fields: [
                .init(tag: 1, value: uint16(1)), .init(tag: 2, value: uint64(1)),
                .init(tag: 4, value: scope), .init(tag: 5, value: d1),
                .init(tag: 6, value: id1), .init(tag: 7, value: sequence([id2])),
                .init(tag: 8, value: sequence([d2])), .init(tag: 10, value: id2),
            ]
        )

        switch type {
        case .deviceCredential:
            return [
                .init(tag: 1, value: id1), .init(tag: 2, value: id2),
                .init(tag: 3, value: uint16(1)), .init(tag: 4, value: Data("active".utf8)),
                .init(tag: 5, value: Data("sign-v1".utf8)), .init(tag: 6, value: Data([0x31])),
                .init(tag: 7, value: Data([0x32])), .init(tag: 8, value: Data("agree-v1".utf8)),
                .init(tag: 9, value: Data([0x33])), .init(tag: 10, value: Data([0x34])),
                .init(tag: 11, value: enrollment), .init(tag: 12, value: Data([0x35])),
            ]
        case .deviceEnrollmentProof:
            return try! SecretSyncCanonicalEncoding.decode(
                enrollment,
                expectedDomain: .deviceEnrollmentProof
            ).fields
        case .deviceTrustRecord:
            return [
                .init(tag: 1, value: d1), .init(tag: 2, value: id1),
                .init(tag: 3, value: id2), .init(tag: 4, value: Data("trusted".utf8)),
                .init(tag: 5, value: uint64(1)),
            ]
        case .scopeSnapshot:
            return try! SecretSyncCanonicalEncoding.decode(
                scope,
                expectedDomain: .secretScopeSnapshot
            ).fields
        case .policyEpoch:
            return try! SecretSyncCanonicalEncoding.decode(
                policy,
                expectedDomain: .secretPolicyEpoch
            ).fields
        case .signedPolicyEpoch:
            return [.init(tag: 1, value: policy), .init(tag: 2, value: Data([0x41]))]
        case .recipientEnvelope:
            return boundFields(id1: id1, d1: d1, id2: id2) + [
                .init(tag: 7, value: id2), .init(tag: 8, value: Data([0x51])),
            ]
        case .recoveryEnvelope:
            return boundFields(id1: id1, d1: d1, id2: id2) + [
                .init(tag: 7, value: id2),
                .init(tag: 8, value: Data("breakGlassRecoveryOnly".utf8)),
                .init(tag: 9, value: Data([0x52])),
            ]
        case .fullLossRecoveryAuthorization:
            return recoveryAuthorizationFields()
        case .purgeRequirement:
            return [
                .init(tag: 1, value: id1), .init(tag: 2, value: uint64(1)),
                .init(tag: 3, value: d1), .init(tag: 4, value: id1),
                .init(tag: 5, value: id2), .init(tag: 6, value: id2),
                .init(tag: 7, value: sequence([Data("plaintext".utf8)])),
            ]
        case .purgeReceipt:
            return [
                .init(tag: 1, value: d1), .init(tag: 2, value: id1),
                .init(tag: 3, value: uint64(1)), .init(tag: 4, value: d2),
                .init(tag: 5, value: id1), .init(tag: 6, value: id2),
                .init(tag: 7, value: id2),
                .init(tag: 8, value: sequence([Data("plaintext".utf8)])),
                .init(tag: 9, value: Data("completed".utf8)),
                .init(tag: 10, value: id2), .init(tag: 11, value: Data([0x53])),
            ]
        case .transitionCommit:
            return [
                .init(tag: 1, value: id1), .init(tag: 2, value: uint64(1)),
                .init(tag: 4, value: d1), .init(tag: 5, value: d2),
                .init(tag: 6, value: id1), .init(tag: 7, value: d1),
                .init(tag: 8, value: sequence([d2])),
                .init(tag: 10, value: sequence([])), .init(tag: 11, value: sequence([])),
                .init(tag: 12, value: id2), .init(tag: 14, value: Data([0x54])),
            ]
        case .controlRecords:
            return [
                .init(tag: 1, value: Data("staged".utf8)),
                .init(tag: 2, value: d1), .init(tag: 3, value: d2),
                .init(tag: 4, value: sequence([d1])),
                .init(tag: 6, value: sequence([])), .init(tag: 7, value: sequence([])),
            ]
        case .freshnessCommitment:
            return [
                .init(tag: 1, value: id1), .init(tag: 2, value: uint64(1)),
                .init(tag: 3, value: d1), .init(tag: 4, value: d2),
            ]
        case .sealedPayload:
            return boundFields(id1: id1, d1: d1, id2: id2)
                + [.init(tag: 7, value: Data([0x55]))]
        case .scopeHead:
            return []
        }
    }

    static func uuid(_ byte: UInt8) -> UUID {
        UUID(uuid: (
            byte, byte, byte, byte, byte, byte, byte, byte,
            byte, byte, byte, byte, byte, byte, byte, byte
        ))
    }

    static func digest(_ byte: UInt8) throws -> SecretRecordDigest {
        try SecretRecordDigest(bytes: Data(repeating: byte, count: 32))
    }

    static func uuidBytesForTesting(_ byte: UInt8) -> Data {
        uuidBytes(byte)
    }

    static func sequenceBytesForTesting(_ values: [Data]) -> Data {
        sequence(values)
    }

    private static func uuidBytes(_ byte: UInt8) -> Data {
        Data(uuid(byte).uuidString.lowercased().utf8)
    }

    private static func uint16(_ value: UInt16) -> Data {
        Data([UInt8(value >> 8), UInt8(value & 0xFF)])
    }

    private static func uint64(_ value: UInt64) -> Data {
        Data((0 ..< 8).map { shift in
            UInt8(truncatingIfNeeded: value >> UInt64((7 - shift) * 8))
        })
    }

    private static func sequence(_ values: [Data]) -> Data {
        var output = uint16(UInt16(values.count))
        for value in values {
            let count = UInt32(value.count)
            output.append(contentsOf: [
                UInt8(count >> 24), UInt8((count >> 16) & 0xFF),
                UInt8((count >> 8) & 0xFF), UInt8(count & 0xFF),
            ])
            output.append(value)
        }
        return output
    }

    private static func boundFields(id1: Data, d1: Data, id2: Data) -> [SecretSyncCanonicalField] {
        [
            .init(tag: 1, value: id1), .init(tag: 2, value: d1),
            .init(tag: 3, value: uint64(1)), .init(tag: 4, value: d1),
            .init(tag: 5, value: id2), .init(tag: 6, value: uint16(1)),
        ]
    }
}

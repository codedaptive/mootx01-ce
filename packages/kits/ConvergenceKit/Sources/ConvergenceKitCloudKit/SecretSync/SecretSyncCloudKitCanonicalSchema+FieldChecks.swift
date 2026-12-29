// SecretSyncCloudKitCanonicalSchema+FieldChecks.swift
//
// Single-field checks used by SecretSyncCloudKitCanonicalSchema.validate.

import ConvergenceKit
import Foundation

extension SecretSyncCloudKitCanonicalSchema {
    static func boundRecord(_ fields: [UInt16: Data], lastTag: UInt16) throws {
        try tags(fields, required: Array(UInt16(1)...lastTag))
        try uuid(fields[1]); try digest(fields[2]); try positiveU64(fields[3])
        try digest(fields[4]); try uuid(fields[5])
        guard try u16Value(fields[6]) == 1 else { try fail() }
    }

    static func tags(
        _ fields: [UInt16: Data],
        required: ClosedRange<Int>,
        optional: Set<UInt16> = []
    ) throws {
        try tags(fields, required: required.map(UInt16.init), optional: optional)
    }

    static func tags(
        _ fields: [UInt16: Data],
        required: [UInt16],
        optional: Set<UInt16> = []
    ) throws {
        let requiredSet = Set(required)
        guard requiredSet.isSubset(of: fields.keys),
              Set(fields.keys).isSubset(of: requiredSet.union(optional)) else { try fail() }
    }

    static func uuid(_ value: Data?) throws {
        guard let value, value.count == 36,
              let text = String(data: value, encoding: .utf8),
              text == text.lowercased(), UUID(uuidString: text) != nil else { try fail() }
    }

    static func digest(_ value: Data?) throws {
        guard value?.count == SecretRecordDigest.byteCount else { try fail() }
    }

    static func u16Value(_ value: Data?) throws -> UInt16 {
        guard let value, value.count == 2 else { try fail() }
        return value.reduce(UInt16(0)) { ($0 << 8) | UInt16($1) }
    }

    @discardableResult
    static func positiveU16(_ value: Data?) throws -> UInt16 {
        let decoded = try u16Value(value)
        guard decoded > 0 else { try fail() }
        return decoded
    }

    private static func u64Value(_ value: Data?) throws -> UInt64 {
        guard let value, value.count == 8 else { try fail() }
        return value.reduce(UInt64(0)) { ($0 << 8) | UInt64($1) }
    }

    @discardableResult
    static func positiveU64(_ value: Data?) throws -> UInt64 {
        let decoded = try u64Value(value)
        guard decoded > 0 else { try fail() }
        return decoded
    }

    static func opaque(_ value: Data?) throws {
        guard let value, !value.isEmpty, value.count <= 65_536 else { try fail() }
    }

    static func algorithm(_ value: Data?) throws {
        guard let value, !value.isEmpty, value.count <= 128,
              String(data: value, encoding: .utf8) != nil else { try fail() }
    }

    static func oneOf(_ value: Data?, _ choices: Set<String>) throws {
        guard let value, let text = String(data: value, encoding: .utf8),
              choices.contains(text) else { try fail() }
    }

    static func exact(_ value: Data?, _ expected: String) throws {
        guard value == Data(expected.utf8) else { try fail() }
    }

    static func nested(
        _ value: Data?,
        domain: SecretSyncCanonicalDomain,
        as type: SecretSyncCloudKitRecordType
    ) throws {
        guard let value else { try fail() }
        let document = try SecretSyncCanonicalEncoding.decode(value, expectedDomain: domain)
        try validate(document, as: type)
    }

    static func validatePredecessor(epoch: UInt64, predecessor: Data?) throws {
        if epoch == 1 {
            guard predecessor == nil else { try fail() }
        } else {
            try digest(predecessor)
        }
    }

    static func required(_ value: Data?) throws -> Data {
        guard let value else { try fail() }
        return value
    }

    static func fail() throws -> Never {
        throw SecretSyncCloudKitError.canonicalSchemaViolation
    }
}

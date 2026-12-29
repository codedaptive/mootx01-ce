// SecretSyncCloudKitCanonicalSchema+SequenceChecks.swift
//
// Length-prefixed sequence checks used by
// SecretSyncCloudKitCanonicalSchema.validate.

import ConvergenceKit
import Foundation

extension SecretSyncCloudKitCanonicalSchema {
    static func recoveryDescriptor(_ value: Data) throws -> Data {
        let values = try sequenceValues(value, allowEmpty: false)
        guard values.count == 7,
              values[1] == Data(RecoveryRecipientDescriptor.agreementAlgorithmIdentifier.utf8),
              values[4] == Data(RecoveryRecipientDescriptor.authorizationSigningAlgorithmIdentifier.utf8),
              values[2] != values[5], values[3] != values[6],
              values[3].count == 65, values[3].first == 0x04,
              values[6].count == 65, values[6].first == 0x04 else { try fail() }
        try uuid(values[0]); try algorithm(values[1]); try opaque(values[2]); try opaque(values[3])
        try algorithm(values[4]); try opaque(values[5]); try opaque(values[6])
        return values[0]
    }

    static func uuidSequence(_ value: Data?) throws -> [Data] {
        let values = try validatedSequence(value, allowEmpty: false, element: uuid)
        try requireSortedUnique(values)
        return values
    }

    static func digestSequence(_ value: Data?, allowEmpty: Bool = false) throws {
        let values = try validatedSequence(value, allowEmpty: allowEmpty, element: digest)
        try requireSortedUnique(values)
    }

    static func purgeCategorySequence(_ value: Data?) throws {
        let allowed = Set(PurgeArtifactCategory.allCases.map(\.rawValue))
        let values = try validatedSequence(value, allowEmpty: false) { item in
            guard let item, let text = String(data: item, encoding: .utf8),
                  allowed.contains(text) else { try fail() }
        }
        try requireSortedUnique(values)
    }

    private static func validatedSequence(
        _ value: Data?,
        allowEmpty: Bool,
        element: (Data?) throws -> Void
    ) throws -> [Data] {
        guard let value else { try fail() }
        let values = try sequenceValues(value, allowEmpty: allowEmpty)
        for item in values { try element(item) }
        return values
    }

    private static func requireSortedUnique(_ values: [Data]) throws {
        for index in values.indices.dropFirst() {
            guard values[index - 1].lexicographicallyPrecedes(values[index]) else {
                try fail()
            }
        }
    }

    private static func sequenceValues(_ value: Data, allowEmpty: Bool) throws -> [Data] {
        let bytes = [UInt8](value)
        guard bytes.count >= 2 else { try fail() }
        let count = Int(bytes[0]) << 8 | Int(bytes[1])
        guard allowEmpty || count > 0 else { try fail() }
        var cursor = 2
        var values: [Data] = []
        values.reserveCapacity(count)
        for _ in 0..<count {
            guard cursor + 4 <= bytes.count else { try fail() }
            let length = (Int(bytes[cursor]) << 24) | (Int(bytes[cursor + 1]) << 16)
                | (Int(bytes[cursor + 2]) << 8) | Int(bytes[cursor + 3])
            cursor += 4
            guard cursor + length <= bytes.count else { try fail() }
            values.append(Data(bytes[cursor..<(cursor + length)]))
            cursor += length
        }
        guard cursor == bytes.count else { try fail() }
        return values
    }
}

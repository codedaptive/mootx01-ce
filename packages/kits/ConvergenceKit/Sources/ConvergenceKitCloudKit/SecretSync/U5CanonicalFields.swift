// Tagged-field reader for SecretSync canonical records.

import CloudKit
import ConvergenceKit
import Foundation

struct U5CanonicalFields {
    private let fields: [UInt16: Data]

    init(
        _ bytes: Data,
        domain: SecretSyncCanonicalDomain,
        required: [UInt16],
        optional: Set<UInt16> = []
    ) throws {
        let document = try SecretSyncCanonicalEncoding.decode(
            bytes,
            expectedDomain: domain
        )
        let dictionary = Dictionary(
            uniqueKeysWithValues: document.fields.map { ($0.tag, $0.value) }
        )
        let requiredSet = Set(required)
        guard requiredSet.isSubset(of: dictionary.keys),
              Set(dictionary.keys).isSubset(of: requiredSet.union(optional)) else {
            throw U5CanonicalError.invalid
        }
        self.fields = dictionary
    }

    static func bound(
        _ value: SecretSyncCloudKitImmutableRecord,
        domain: SecretSyncCanonicalDomain
    ) throws -> U5CanonicalFields {
        try U5CanonicalFields(
            value.canonicalBytes,
            domain: domain,
            required: Array(1...7).map(UInt16.init)
        )
    }

    func data(_ tag: UInt16) throws -> Data {
        guard let value = fields[tag] else { throw U5CanonicalError.invalid }
        return value
    }

    func optionalData(_ tag: UInt16) -> Data? { fields[tag] }

    func uuid(_ tag: UInt16) throws -> UUID { try Self.uuid(data(tag)) }

    static func uuid(_ value: Data) throws -> UUID {
        guard value.count == 36,
              let text = String(data: value, encoding: .utf8),
              text == text.lowercased(),
              let uuid = UUID(uuidString: text) else {
            throw U5CanonicalError.invalid
        }
        return uuid
    }

    func uint16(_ tag: UInt16) throws -> UInt16 {
        let value = try data(tag)
        guard value.count == 2 else { throw U5CanonicalError.invalid }
        return value.reduce(UInt16.zero) { ($0 << 8) | UInt16($1) }
    }

    func uint64(_ tag: UInt16) throws -> UInt64 {
        let value = try data(tag)
        guard value.count == 8 else { throw U5CanonicalError.invalid }
        return value.reduce(UInt64.zero) { ($0 << 8) | UInt64($1) }
    }

    func digest(_ tag: UInt16) throws -> SecretRecordDigest {
        try SecretRecordDigest(bytes: data(tag))
    }

    func optionalDigest(_ tag: UInt16) throws -> SecretRecordDigest? {
        try fields[tag].map(SecretRecordDigest.init(bytes:))
    }

    func string(_ tag: UInt16) throws -> String { try Self.string(data(tag)) }

    static func string(_ value: Data) throws -> String {
        guard let text = String(data: value, encoding: .utf8), !text.isEmpty else {
            throw U5CanonicalError.invalid
        }
        return text
    }

    func digestSequence(_ tag: UInt16) throws -> [SecretRecordDigest] {
        try Self.sequence(data(tag)).map(SecretRecordDigest.init(bytes:))
    }

    func uuidSequence(_ tag: UInt16) throws -> [UUID] {
        try Self.sequence(data(tag)).map(Self.uuid)
    }

    func stringSequence(_ tag: UInt16) throws -> [String] {
        try Self.sequence(data(tag)).map(Self.string)
    }

    static func sequence(_ data: Data) throws -> [Data] {
        let bytes = [UInt8](data)
        guard bytes.count >= 2 else { throw U5CanonicalError.invalid }
        let count = Int(bytes[0]) << 8 | Int(bytes[1])
        var cursor = 2
        var result: [Data] = []
        result.reserveCapacity(count)
        for _ in 0..<count {
            guard cursor + 4 <= bytes.count else { throw U5CanonicalError.invalid }
            let length = Int(bytes[cursor]) << 24
                | Int(bytes[cursor + 1]) << 16
                | Int(bytes[cursor + 2]) << 8
                | Int(bytes[cursor + 3])
            cursor += 4
            guard cursor + length <= bytes.count else { throw U5CanonicalError.invalid }
            result.append(Data(bytes[cursor..<(cursor + length)]))
            cursor += length
        }
        guard cursor == bytes.count else { throw U5CanonicalError.invalid }
        return result
    }
}

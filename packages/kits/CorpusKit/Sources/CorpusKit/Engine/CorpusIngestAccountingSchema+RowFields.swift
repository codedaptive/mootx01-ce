import Foundation
import PersistenceKit
import SubstrateTypes

extension CorpusIngestAccountingSchema {
    static func canonicalChunkID(_ row: StorageRow) throws {
        let value = try text(row, "chunk_id")
        guard let uuid = UUID(uuidString: value), uuid.uuidString.lowercased() == value else {
            throw CorpusKitError.decodingFailure("Chunk UUID must be canonical lowercase hyphenated text")
        }
    }

    static func text(_ row: StorageRow, _ column: String) throws -> String {
        guard case .text(let value)? = row[column] else {
            throw CorpusKitError.decodingFailure("Invalid required text column \(column)")
        }
        return value
    }

    static func integer(_ row: StorageRow, _ column: String) throws -> Int64 {
        guard case .int(let value)? = row[column] else {
            throw CorpusKitError.decodingFailure("Invalid required integer column \(column)")
        }
        return value
    }

    static func blob(_ row: StorageRow, _ column: String) throws -> Data {
        guard case .blob(let value)? = row[column] else {
            throw CorpusKitError.decodingFailure("Invalid required blob column \(column)")
        }
        return value
    }

    static func timestamp(_ row: StorageRow, _ column: String) throws -> Date {
        switch row[column] ?? .null {
        case .timestamp(let value) where value.timeIntervalSince1970.isFinite:
            return value
        case .text(let value):
            if let date = PersistenceKit.ISO8601.date(from: value) { return date }
            fallthrough
        default:
            throw CorpusKitError.decodingFailure("Invalid required ISO8601 timestamp column \(column)")
        }
    }

    static func bitmap(_ row: StorageRow, _ column: String) throws -> Int64 {
        let value = try integer(row, column)
        guard value & ~v1Bits == 0 else {
            throw CorpusKitError.decodingFailure("Unknown v1 bits in \(column)")
        }
        return value
    }

    static func nonnegative(_ value: Int64) throws -> Int64 {
        guard value >= 0 else { throw CorpusKitError.decodingFailure("Negative accounting counter") }
        return value
    }

    static func positive(_ value: Int64) throws -> Int64 {
        guard value > 0 else { throw CorpusKitError.decodingFailure("Nonpositive accounting counter") }
        return value
    }

    static func checkIdentity(_ value: String, after previous: String?) throws {
        guard !value.isEmpty else { throw CorpusKitError.decodingFailure("Empty accounting identity") }
        // Swift String equality normalizes Unicode; accounting identities must not.
        if let previous, !previous.utf8.lexicographicallyPrecedes(value.utf8) {
            throw CorpusKitError.decodingFailure("Duplicate or unsorted accounting identity")
        }
    }
}

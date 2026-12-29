import Foundation
import PersistenceKit
import SubstrateTypes

extension LocusInventorySnapshotInterpreter {
    static func text(_ row: StorageRow, _ table: String, _ column: String) throws -> String {
        guard case .text(let value)? = row[column] else { throw corrupt(table, column, "must be text") }
        return value
    }

    static func optionalText(_ row: StorageRow, _ table: String, _ column: String) throws -> String? {
        guard let value = row[column] else { return nil }
        switch value {
        case .null: return nil
        case .text(let result): return result
        default: throw corrupt(table, column, "must be text or null")
        }
    }

    static func uuidText(_ row: StorageRow, _ table: String, _ column: String) throws -> UUID {
        let value = try text(row, table, column)
        guard let result = UUID(uuidString: value) else { throw corrupt(table, column, "must be a UUID") }
        return result
    }

    private static func optionalUUIDText(_ row: StorageRow, _ table: String, _ column: String) throws -> UUID? {
        guard let value = try optionalText(row, table, column) else { return nil }
        guard let result = UUID(uuidString: value) else { throw corrupt(table, column, "must be a UUID or null") }
        return result
    }

    static func uuidTextOrNative(_ row: StorageRow, _ table: String, _ column: String) throws -> UUID {
        switch row[column] {
        case .uuid(let value): return value
        case .text(let value):
            guard let result = UUID(uuidString: value) else {
                throw corrupt(table, column, "must be a UUID")
            }
            return result
        default: throw corrupt(table, column, "must be a UUID")
        }
    }

    static func optionalUUIDTextOrNative(_ row: StorageRow, _ table: String, _ column: String) throws -> UUID? {
        guard let value = row[column] else { return nil }
        switch value {
        case .null: return nil
        case .uuid(let result): return result
        case .text(let text):
            guard let result = UUID(uuidString: text) else {
                throw corrupt(table, column, "must be a UUID or null")
            }
            return result
        default: throw corrupt(table, column, "must be a UUID or null")
        }
    }

    static func integer(_ row: StorageRow, _ table: String, _ column: String) throws -> Int64 {
        guard case .int(let value)? = row[column] else { throw corrupt(table, column, "must be an integer") }
        return value
    }

    static func optionalInt(_ row: StorageRow, _ table: String, _ column: String) throws -> Int64? {
        guard let value = row[column] else { return nil }
        switch value {
        case .null: return nil
        case .int(let result): return result
        default: throw corrupt(table, column, "must be an integer or null")
        }
    }

    static func bitmap(_ row: StorageRow, _ table: String, _ column: String) throws -> Int64 {
        guard case .bitmap(let value)? = row[column] else { throw corrupt(table, column, "must be a bitmap") }
        return value
    }

    /// Requires a native timestamp or valid ISO8601 text; otherwise throws a corrupt-row error.
    static func timestamp(_ row: StorageRow, _ table: String, _ column: String) throws -> Date {
        switch row[column] {
        case .timestamp(let value): return value
        case .text(let text):
            guard let date = ISO8601.date(from: text) else {
                throw corrupt(table, column, "must be a timestamp or ISO8601 text")
            }
            return date
        default: throw corrupt(table, column, "must be a timestamp")
        }
    }

    /// Reads a timestamp or ISO8601 text, returning nil for missing cells, null or unparseable text.
    static func optionalTimestamp(_ row: StorageRow, _ table: String, _ column: String) throws -> Date? {
        guard let value = row[column] else { return nil }
        switch value {
        case .null: return nil
        case .timestamp(let result): return result
        case .text(let text): return ISO8601.date(from: text)
        default: throw corrupt(table, column, "must be a timestamp or null")
        }
    }

    static func hlc(_ row: StorageRow, _ table: String, _ column: String) throws -> HLC {
        guard case .hlc(let value)? = row[column] else { throw corrupt(table, column, "must be an HLC") }
        return value
    }

    static func optionalHLC(_ row: StorageRow, _ table: String, _ column: String) throws -> HLC? {
        guard let value = row[column] else { return nil }
        switch value {
        case .null: return nil
        case .hlc(let result): return result
        default: throw corrupt(table, column, "must be an HLC or null")
        }
    }

    static func optionalDigest(_ row: StorageRow, _ table: String, _ column: String) throws {
        guard let value = row[column] else { return }
        switch value {
        case .null: return
        case .blob(let bytes) where bytes.count == 32: return
        default: throw corrupt(table, column, "must be a 32-byte blob or null")
        }
    }

    static func optionalMerkleRoot(_ row: StorageRow, _ table: String, _ column: String) throws -> MerkleRoot? {
        guard let value = row[column] else { return nil }
        switch value {
        case .null: return nil
        case .blob(let bytes) where bytes.count == 32: return MerkleRoot(bytes: Array(bytes))
        default: throw corrupt(table, column, "must be a 32-byte blob or null")
        }
    }

    static func optionalJSON(_ row: StorageRow, _ table: String, _ column: String) throws {
        guard let value = row[column] else { return }
        switch value {
        case .null: return
        case .json(let data):
            guard (try? JSONSerialization.jsonObject(with: data, options: [.fragmentsAllowed])) != nil else {
                throw corrupt(table, column, "must contain valid JSON")
            }
        default: throw corrupt(table, column, "must be JSON or null")
        }
    }

    static func corrupt(_ table: String, _ column: String, _ reason: String) -> LocusInventorySnapshotError {
        .corruptRow(table: table, column: column, reason: reason)
    }
}

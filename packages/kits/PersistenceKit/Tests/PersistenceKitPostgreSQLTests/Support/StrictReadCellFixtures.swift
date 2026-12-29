// StrictReadCellFixtures.swift
//
// The hand-built cells, the corruption reader and the declared types
// of PostgreSQLStrictReadTests (PostgreSQLStrictReadTests.swift).

@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import NIOCore
import PersistenceKit
import PostgresNIO
import SubstrateTypes
import Testing

extension PostgreSQLStrictReadTests {
    static func cell(_ bytes: [UInt8]?, _ type: PostgresDataType, column: String = "c") -> PostgresCell {
        PostgresCell(bytes: bytes.map { ByteBuffer(bytes: $0) }, dataType: type, format: .binary,
                     columnName: column, columnIndex: 0)
    }

    /// The `corruptStoredValue` fields, or nil when `body` did not throw it.
    static func corruption(_ body: () throws -> TypedValue) -> (table: String, column: String, text: String)? {
        do {
            let value = try body()
            Issue.record("expected corruptStoredValue, read \(value)")
            return nil
        } catch StorageError.corruptStoredValue(let table, let column, let text) {
            return (table, column, text)
        } catch {
            Issue.record("expected corruptStoredValue, got \(error)")
            return nil
        }
    }

    static let declaredTypes: [ColumnType] =
        [.uuid, .bitmap, .int, .text, .timestamp, .float, .bool, .blob, .json, .hlc, .fingerprint]
}

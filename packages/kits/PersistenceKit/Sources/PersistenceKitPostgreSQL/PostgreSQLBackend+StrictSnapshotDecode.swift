// PostgreSQLBackend+StrictSnapshotDecode.swift
//
// PostgreSQLBackend strict inventory snapshot decoding.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

extension PostgreSQLBackend {

    /// Snapshot decoding is intentionally stricter than ordinary v1 reads:
    /// SQL NULL remains `.null`, but a present value that cannot decode as its
    /// declared type fails the complete inventory capture. A timestamp
    /// outside the codec's range fails it with `corruptStoredValue` naming
    /// `table`, as the row reader does (PERSISTENCEKIT_SPEC I-3).
    func strictSnapshotRow(
        _ row: PostgresRow, table: String, columns: [ColumnDeclaration]
    ) throws -> [String: TypedValue] {
        let access = row.makeRandomAccess()
        var values: [String: TypedValue] = [:]
        for column in columns {
            values[column.name] = try strictSnapshotValue(access[column.name], table: table, column: column)
        }
        return values
    }

    private func strictSnapshotValue(
        _ cell: PostgresRandomAccessRow.Element,
        table: String,
        column: ColumnDeclaration
    ) throws -> TypedValue {
        func mismatch(_ error: Error) -> StorageError {
            StorageError.typeMismatch(column: column.name, expected: column.type, actual: String(describing: error))
        }
        do {
            switch column.type {
            case .uuid:
                guard let value: UUID = try cell.decode(UUID?.self, context: .default) else { return .null }
                return .uuid(value)
            case .bitmap:
                guard let value: Int64 = try cell.decode(Int64?.self, context: .default) else { return .null }
                return .bitmap(value)
            case .int:
                guard let value: Int64 = try cell.decode(Int64?.self, context: .default) else { return .null }
                return .int(value)
            case .text:
                guard let value: String = try cell.decode(String?.self, context: .default) else { return .null }
                return .text(value)
            case .timestamp:
                // Through the codec, not PostgresNIO's `Date` (PostgresTimestampCell).
                guard let value = try cell.decode(PostgresTimestampCell?.self, context: .default) else { return .null }
                return .timestamp(try value.date(table: table, column: column.name))
            case .float:
                guard let value: Double = try cell.decode(Double?.self, context: .default) else { return .null }
                return .float(value)
            case .bool:
                guard let value: Bool = try cell.decode(Bool?.self, context: .default) else { return .null }
                return .bool(value)
            case .blob:
                guard let value: ByteBuffer = try cell.decode(ByteBuffer?.self, context: .default) else { return .null }
                return .blob(Data(buffer: value))
            case .json:
                guard let value: String = try cell.decode(String?.self, context: .default) else { return .null }
                return .json(Data(value.utf8))
            case .hlc:
                guard let value: Int64 = try cell.decode(Int64?.self, context: .default) else { return .null }
                return .hlc(HLC(packed: UInt64(bitPattern: value)))
            case .fingerprint:
                guard let value: ByteBuffer = try cell.decode(ByteBuffer?.self, context: .default) else { return .null }
                let data = Data(buffer: value)
                guard data.count == 32 else {
                    throw StorageError.typeMismatch(column: column.name, expected: column.type, actual: "BYTEA length \(data.count)")
                }
                return .fingerprint(Self.snapshotFingerprint(data))
            }
        } catch let error as StorageError {
            throw error
        } catch {
            throw mismatch(error)
        }
    }

    private static func snapshotFingerprint(_ data: Data) -> Fingerprint256 {
        func word(_ offset: Int) -> UInt64 {
            data[offset..<(offset + 8)].withUnsafeBytes { $0.load(as: UInt64.self).littleEndian }
        }
        return Fingerprint256(block0: word(0), block1: word(8), block2: word(16), block3: word(24))
    }
}

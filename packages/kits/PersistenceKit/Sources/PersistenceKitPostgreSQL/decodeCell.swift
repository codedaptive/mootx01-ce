// decodeCell.swift
//
// One PostgreSQL result cell to TypedValue by its declared column type.

import Foundation
import PersistenceKit
import SubstrateTypes
@preconcurrency import PostgresNIO
import Logging

/// Decode one PostgreSQL result cell into a `TypedValue` by its declared
/// column type (PERSISTENCEKIT_SPEC I-3a). SQL NULL in a column of an
/// accepted server type is `.null`. Any other
/// failure, a server type the declared type does not read from
/// (`postgresServerTypes(readAs:)`), bytes that do not
/// decode, or a fingerprint that is not exactly 32 bytes, throws
/// `StorageError.corruptStoredValue` naming the table and column, never
/// `.null`: NULL carries meaning (a grant whose `revoked_at` is NULL is live,
/// GENIUSLOCUSKIT_SPEC I-9a), so an unreadable value must not take it. The
/// stored text is "postgres read failed: " and the decode failure's kind and
/// types, never the value, except for a timestamp outside 0001-9999, which
/// names the stored value (`PostgresTimestampCell.date(table:column:)`).
///
/// Module-internal so `PostgreSQLBackend.datasetColumnStats` can call it for aggregate
/// MIN/MAX decoding without duplicating the type-switch logic.
func decodeCell(
    _ cell: PostgresRandomAccessRow.Element, type: ColumnType, table: String, column: String
) throws -> TypedValue {
    func corrupt(_ detail: String) -> StorageError {
        .corruptStoredValue(table: table, column: column, storedText: "postgres read failed: \(detail)")
    }
    // The server types each declared type reads from: the types the
    // decoder accepts, and the types the DDL emits for it
    // (`PostgreSQLSchemaEmitter.typeSQL`). PostgresNIO alone is wider: its
    // String decode reads any server type as text, its ByteBuffer decode takes
    // any type, its Int64 and Double decodes widen narrower types, and
    // `PostgresTimestampCell` also reads a plain TIMESTAMP.
    // A cell of any other server type is corrupt, SQL NULL included: the type
    // is checked before nullability, so a NULL in a column whose server type
    // has drifted is refused (matches the Rust port).
    if !postgresServerTypes(readAs: type).contains(cell.dataType) {
        throw corrupt("server type \(cell.dataType) is not read as \(type)")
    }
    do {
        switch type {
        case .uuid:
            guard let u = try cell.decode(UUID?.self, context: .default) else { return .null }
            return .uuid(u)
        case .bitmap:
            guard let i = try cell.decode(Int64?.self, context: .default) else { return .null }
            return .bitmap(i)
        case .int:
            guard let i = try cell.decode(Int64?.self, context: .default) else { return .null }
            return .int(i)
        case .text:
            guard let s = try cell.decode(String?.self, context: .default) else { return .null }
            return .text(s)
        case .timestamp:
            // Through the codec, not PostgresNIO's `Date` (PostgresTimestampCell).
            guard let t = try cell.decode(PostgresTimestampCell?.self, context: .default) else { return .null }
            return .timestamp(try t.date(table: table, column: column))
        case .float:
            guard let f = try cell.decode(Double?.self, context: .default) else { return .null }
            return .float(f)
        case .bool:
            guard let b = try cell.decode(Bool?.self, context: .default) else { return .null }
            return .bool(b)
        case .blob:
            guard let d = try cell.decode(ByteBuffer?.self, context: .default) else { return .null }
            return .blob(Data(buffer: d))
        case .json:
            guard let s = try cell.decode(String?.self, context: .default) else { return .null }
            return .json(Data(s.utf8))
        case .hlc:
            guard let i = try cell.decode(Int64?.self, context: .default) else { return .null }
            // Use the canonical inverse: HLC(packed:) matches HLC.packed's
            // layout (node<<56 | logical<<40 | physical).
            return .hlc(HLC(packed: UInt64(bitPattern: i)))
        case .fingerprint:
            guard let d = try cell.decode(ByteBuffer?.self, context: .default) else { return .null }
            let data = Data(buffer: d)
            // The wire form is exactly 32 bytes (B-21); any other length is corrupt.
            guard data.count == 32 else { throw corrupt("fingerprint is \(data.count) bytes, not 32") }
            let b0 = data[0..<8].withUnsafeBytes { $0.load(as: UInt64.self).littleEndian }
            let b1 = data[8..<16].withUnsafeBytes { $0.load(as: UInt64.self).littleEndian }
            let b2 = data[16..<24].withUnsafeBytes { $0.load(as: UInt64.self).littleEndian }
            let b3 = data[24..<32].withUnsafeBytes { $0.load(as: UInt64.self).littleEndian }
            return .fingerprint(Fingerprint256(block0: b0, block1: b1, block2: b2, block3: b3))
        }
    } catch let error as StorageError {
        throw error
    } catch let error as PostgresDecodingError {
        // The error's own description can carry the cell's bytes; only its
        // kind and the two types are kept.
        throw corrupt("\(error.code) decoding server type \(error.postgresType) as \(type)")
    } catch {
        throw corrupt("decode error as \(type)")
    }
}

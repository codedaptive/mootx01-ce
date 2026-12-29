// SQLiteBackend+UpdateRowSupport.swift
//
// The backend's key cells and row collection for updates.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// A mutation's raw key cell. `integer` holds an SQLITE_INTEGER cell's
    /// value only when the table's key is one declared `.int` column.
    struct MutationKeyCell {
        let storageClass: Int32
        let text: String?
        let integer: Int64?

        init(stmt: SQLiteStatement, index: Int32, integerKey: Bool) {
            storageClass = stmt.columnType(index)
            text = stmt.columnText(index)
            integer = integerKey && storageClass == SQLITE_INTEGER ? stmt.columnInt64(index) : nil
        }

        func rowKey(primaryKey: [String]) -> RowKey? {
            if let integer { return RowKeyDerivation.integerRowKey(integer) }
            guard storageClass == SQLITE_TEXT, let text else { return nil }
            if primaryKey.count == 1, !text.isEmpty {
                return RowKeyDerivation.deterministicRowKey(from: text)
            }
            return RowKeyDerivation.uuid(fromText: text)
        }
    }

    struct UpdateAgreement {
        let keyCell: MutationKeyCell?
        var values: [String: TypedValue]?
    }

    static func foldColumnName(_ name: String) -> String {
        asciiLowercased(name)
    }

    func physicalGeneratedColumnNames(table: String) throws -> Set<String> {
        let stmt = try connection.prepare("SELECT name FROM pragma_table_xinfo(?1) WHERE hidden IN (2,3)")
        defer { stmt.finalize() }
        try stmt.bind(.text(table), at: 1)
        var names: Set<String> = []
        while try stmt.step() {
            if let name = stmt.columnText(0) { names.insert(Self.foldColumnName(name)) }
        }
        return names
    }

    func collectUpdateRows(
        stmt: SQLiteStatement, table: String, schema: TableDeclaration?,
        keyColumn: String, projection: [String], returningRows: Bool
    ) throws -> (firstKeyCell: MutationKeyCell?, classes: [[TypedValue]: UpdateAgreement]) {
        guard returningRows else {
            _ = try stmt.step()
            return (nil, [:])
        }
        var firstKeyCell: MutationKeyCell?
        var classes: [[TypedValue]: UpdateAgreement] = [:]
        let integerKey = hasIntegerKey(table)
        // Step errors escape before any notification. Cell decode refusals do
        // not undo the applied UPDATE, so only the row payload becomes nil.
        while try stmt.step() {
            var keyCell: MutationKeyCell?
            var decoded: [String: TypedValue] = [:]
            for i in 0..<stmt.columnCount() {
                let name = stmt.columnName(i)
                if Self.foldColumnName(name) == Self.foldColumnName(keyColumn) {
                    keyCell = MutationKeyCell(stmt: stmt, index: i, integerKey: integerKey)
                }
                decoded[name] = try? readColumn(stmt: stmt, index: i, schema: schema, columnName: name, table: table)
            }
            if firstKeyCell == nil { firstKeyCell = keyCell }
            let projected = projection.compactMap { decoded[$0] }
            guard projected.count == projection.count else { continue }
            let values = decoded.count == Int(stmt.columnCount()) ? decoded : nil
            if var agreement = classes[projected] {
                if agreement.values != values { agreement.values = nil }
                classes[projected] = agreement
            } else {
                classes[projected] = UpdateAgreement(keyCell: keyCell, values: values)
            }
        }
        return (firstKeyCell, classes)
    }
}

// DatasetTools+ParseInlineRows.swift
// Inline JSON rows parsing.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    /// Parse inline rows from a JSONValue array into a DatasetSchema and typed rows.
    ///
    /// Each array element must be a JSON object. Column schema is derived from the
    /// provided columnSpecs (all names already validated by the caller).
    static func parseInlineRows(
        _ value: JSONValue,
        columnSpecs: [ColumnSpec]
    ) throws -> ParseResult {
        guard let arr = value.arrayValue else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "moot_file_dataset: rows must be a JSON array")
        }

        // Build column declarations from provided specs (names already validated).
        let columnDecls = columnSpecs.map { spec in
            ColumnDeclaration(name: spec.name, type: spec.columnType ?? .text)
        }
        let schema = DatasetSchema(columns: columnDecls, primaryKeyColumn: nil)

        var typedRows: [[String: TypedValue]] = []
        typedRows.reserveCapacity(arr.count)
        for element in arr {
            guard let obj = element.objectValue else {
                throw JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: "moot_file_dataset: each row must be a JSON object")
            }
            var row: [String: TypedValue] = [:]
            for spec in columnSpecs {
                if let jv = obj[spec.name] {
                    row[spec.name] = jsonValueToTyped(jv, hint: spec.columnType)
                } else {
                    row[spec.name] = .null
                }
            }
            // Keys not in the column spec are silently dropped (no unknown-column path).
            typedRows.append(row)
        }

        return ParseResult(schema: schema, rows: typedRows)
    }

    /// Convert a JSONValue to TypedValue, optionally using a column type hint.
    ///
    /// Note: JSONValue uses `.integer(Int64)` for JSON integer numbers (not `.int`).
    /// `.integer` is the integer case of the JSONValue enum in AriaMcpKit; TypedValue
    /// uses `.int(Int64)` for integer storage. These are distinct enum types.
    private static func jsonValueToTyped(_ jv: JSONValue, hint: ColumnType?) -> TypedValue {
        switch jv {
        case .null:
            return .null
        case .bool(let b):
            return .bool(b)
        // JSONValue.integer is the JSON integer number case (Int64).
        case .integer(let i):
            return .int(i)
        case .double(let d):
            // Promote to int if hint demands it and the value is losslessly representable.
            if let h = hint, h == .int, let i = Int64(exactly: d) { return .int(i) }
            return .float(d)
        case .string(let s):
            if let h = hint {
                return parseTypedValue(s, as: h)
            }
            // Type inference on string values: try Int64, then finite Double, else text.
            if let i = Int64(s) { return .int(i) }
            if let d = Double(s), d.isFinite { return .float(d) }
            return .text(s)
        case .object, .array:
            // Nested structures stored as text in v1 (no nested-document storage).
            return .text("\(jv)")
        }
    }
}

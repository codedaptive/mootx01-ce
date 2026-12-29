// DatasetTools+ColumnSpec.swift
// The column specification from the `columns` argument and its parser.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    // MARK: - Column spec parsing

    /// A partially-parsed column specification from the `columns` argument.
    struct ColumnSpec {
        let name: String
        let columnType: ColumnType?
    }

    static func parseColumnSpecs(_ value: JSONValue?) throws -> [ColumnSpec] {
        guard let arr = value?.arrayValue else { return [] }
        return try arr.map { element in
            guard let obj = element.objectValue,
                  let name = obj["name"]?.stringValue else {
                throw JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: "moot_file_dataset: each column must be an object with 'name'")
            }
            let colType: ColumnType?
            if let typeStr = obj["type"]?.stringValue {
                switch typeStr.lowercased() {
                case "text", "string": colType = .text
                case "int", "integer": colType = .int
                case "float", "real", "double": colType = .float
                case "bool", "boolean": colType = .bool
                default:
                    throw JSONRPCError(
                        code: JSONRPCErrorCode.invalidParams,
                        message: "moot_file_dataset: unknown column type '\(typeStr)'. " +
                        "Supported: text, int, float, bool")
                }
            } else {
                colType = nil  // Will be inferred from values.
            }
            return ColumnSpec(name: name, columnType: colType)
        }
    }
}

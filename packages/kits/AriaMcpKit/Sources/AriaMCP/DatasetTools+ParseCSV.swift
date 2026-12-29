// DatasetTools+ParseCSV.swift
// CSV file parsing with per-column type inference.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    /// Parse a CSV file into a DatasetSchema and typed rows.
    ///
    /// Header row required (first line). Type inference per column: try Int64,
    /// then finite Double, else TEXT. Empty cells → null. Returns parsed rows without writing.
    ///
    /// RFC-4180 CSV handling:
    ///   - Fields may be quoted (double-quote wrapper, double-double-quote escape).
    ///   - Bare (unquoted) fields are trimmed of leading/trailing whitespace.
    ///   - CRLF and LF line endings are both accepted.
    ///   - Empty string in an unquoted cell → TypedValue.null.
    ///
    /// When `columnHints` is non-empty and the hint carries a type, the declared
    /// type overrides inference for that column.
    static func parseCSV(
        at path: String,
        columnHints: [ColumnSpec]
    ) throws -> ParseResult {
        let data: Data
        do {
            data = try Data(contentsOf: URL(fileURLWithPath: path))
        } catch {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "moot_file_dataset: cannot read csv_path: " +
                error.localizedDescription)
        }
        guard let content = String(data: data, encoding: .utf8) else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "moot_file_dataset: csv_path is not valid UTF-8")
        }

        let csvLines = splitCSVLines(content)
        guard !csvLines.isEmpty else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "moot_file_dataset: csv_path is empty (header row required)")
        }

        // Parse header row to get column names.
        let headers = parseCSVRecord(csvLines[0])
        guard !headers.isEmpty else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "moot_file_dataset: CSV header row is empty")
        }

        // Validate all header-derived column names.
        for h in headers {
            do { try validateSQLIdentifier(h) } catch {
                throw JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: "moot_file_dataset: CSV header \"\(h)\" is not a valid " +
                    "column identifier. Column names must match [A-Za-z_][A-Za-z0-9_]*.")
            }
        }

        // Build hint lookup for type overrides (column-name → ColumnType).
        let hintMap = Dictionary(
            uniqueKeysWithValues: columnHints.compactMap { spec -> (String, ColumnType)? in
                guard let t = spec.columnType else { return nil }
                return (spec.name, t)
            }
        )

        // Accumulate raw cell values per column for type inference.
        let dataLines = Array(csvLines.dropFirst())
        var rawRowsByCol: [String: [String?]] = [:]
        for h in headers { rawRowsByCol[h] = [] }

        for line in dataLines {
            let fields = parseCSVRecord(line)
            for (i, h) in headers.enumerated() {
                // Empty string → nil (converts to TypedValue.null during build phase).
                let val: String? = i < fields.count && !fields[i].isEmpty ? fields[i] : nil
                rawRowsByCol[h, default: []].append(val)
            }
        }

        // Infer column types from values, or use the caller-supplied hint.
        var columnDecls: [ColumnDeclaration] = []
        var columnTypes: [String: ColumnType] = [:]
        for h in headers {
            let colType: ColumnType
            if let ht = hintMap[h] {
                colType = ht
            } else {
                let nonNilValues = rawRowsByCol[h]?.compactMap { $0 } ?? []
                colType = inferColumnType(from: nonNilValues)
            }
            columnDecls.append(ColumnDeclaration(name: h, type: colType))
            columnTypes[h] = colType
        }

        let schema = DatasetSchema(columns: columnDecls, primaryKeyColumn: nil)

        // Build typed rows.
        let rowCount = rawRowsByCol.values.first?.count ?? 0
        var typedRows: [[String: TypedValue]] = []
        typedRows.reserveCapacity(rowCount)
        for i in 0..<rowCount {
            var row: [String: TypedValue] = [:]
            for h in headers {
                let raw = rawRowsByCol[h]?[i] ?? nil
                let colType = columnTypes[h] ?? .text
                row[h] = parseTypedValue(raw, as: colType)
            }
            typedRows.append(row)
        }

        return ParseResult(schema: schema, rows: typedRows)
    }

    // MARK: - Type inference and conversion

    /// Infer the column type from a sample of non-nil string values.
    ///
    /// Strategy: if every sample parses as Int64 → .int;
    /// if every sample parses as finite Double → .float; else .text.
    /// Empty samples default to .text.
    private static func inferColumnType(from values: [String]) -> ColumnType {
        guard !values.isEmpty else { return .text }
        if values.allSatisfy({ Int64($0) != nil }) { return .int }
        if values.allSatisfy({ Double($0)?.isFinite == true }) { return .float }
        return .text
    }
}

// DatasetTools+DirectFileDataset.swift
// The typed v2 lower for moot_file_dataset.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    static func directFileDataset(
        arguments: [String: JSONValue],
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date
    ) async throws -> JSONValue {
        let name = try requireString(arguments, "name")
        let location = try requireString(arguments, "location")
        let wing = arguments["wing"]?.stringValue
        let sensitivity = try decodeSensitivity(arguments["sensitivity"])
        let columnSpecs = try parseColumnSpecs(arguments["columns"])
        let hasCSV = arguments["csv_path"] != nil
        let hasRows = arguments["rows"] != nil
        guard !(hasCSV && hasRows) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams, message: "moot_file_dataset: supply either rows or csv_path, not both")
        }
        for column in columnSpecs {
            try validateSQLIdentifier(column.name)
        }

        let schema: DatasetSchema
        let rows: [[String: TypedValue]]
        let source: String
        if let csv = arguments["csv_path"]?.stringValue {
            let resolved = try resolveCSVPath(csv)
            let parsed = try parseCSV(at: resolved, columnHints: columnSpecs)
            schema = parsed.schema
            rows = parsed.rows
            source = "csv:\(URL(fileURLWithPath: resolved).lastPathComponent)"
        } else if let inline = arguments["rows"] {
            guard !columnSpecs.isEmpty else {
                throw JSONRPCError(code: JSONRPCErrorCode.invalidParams, message: "moot_file_dataset: columns is required when using inline rows")
            }
            let parsed = try parseInlineRows(inline, columnSpecs: columnSpecs)
            schema = parsed.schema
            rows = parsed.rows
            source = "inline_rows:\(name)"
        } else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams, message: "moot_file_dataset: either rows or csv_path is required")
        }

        let datasetID = UUID()
        let columnSummaries = schema.columns.map {
            DatasetColumnSummary(name: $0.name, dataType: $0.type.rawValue.uppercased())
        }
        let drawer = try await kit.fileDataset(handle, DatasetFilingFrame(
            datasetID: datasetID,
            schema: schema,
            rows: rows,
            columns: columnSummaries,
            sourceDescription: source,
            wing: wing,
            room: location,
            addedBy: "aria-v2",
            sensitivity: sensitivity,
            udcCode: "000"), now: now)

        let store = try await kit.datasetStore(for: handle)

        var signatures = "computed"
        do {
            let sampled = try await store.queryRows(
                id: datasetID, predicate: nil, orderBy: [],
                limit: datasetSignatureSampleSize, offset: nil, columns: nil)
            var statistics: [String: ColumnStats] = [:]
            for column in schema.columns {
                statistics[column.name] = try await store.columnStats(id: datasetID, column: column.name)
            }
            _ = try await kit.computeDatasetSignatures(
                handle: handle, drawerId: drawer.id, columns: columnSummaries,
                columnStats: statistics, sampledRows: sampled, now: now)
        } catch {
            signatures = "pending (\(error.localizedDescription))"
        }
        var data: [String: JSONValue] = [
            "dataset_id": .string(datasetID.uuidString.lowercased()),
            "handle_memory_id": .string(drawer.id),
            "name": .string(name),
            "location": .string(location),
            "columns": .integer(Int64(schema.columns.count)),
            "rows": .integer(Int64(rows.count)),
            "source": .string(source),
            "sensitivity": .string(String(describing: sensitivity)),
            "signatures": .string(signatures),
        ]
        if let wing { data["wing"] = .string(wing) }
        return .object(data)
    }
}

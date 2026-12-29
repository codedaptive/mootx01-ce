// DatasetTools+DirectDatasetQuery.swift
// The typed v2 lower for moot_dataset_query and the handle schema it checks against.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    static func directDatasetQuery(
        arguments: [String: JSONValue],
        kit: GeniusLocusKit,
        handle: EstateHandle
    ) async throws -> JSONValue {
        let datasetID = try directDatasetID(arguments)
        let drawer: Drawer
        do {
            drawer = try await kit.resolveActiveDatasetHandle(in: handle, datasetId: datasetID)
        } catch {
            throw DirectFailure.datasetUnavailable
        }
        guard let content = try? DatasetHandleContent.decode(from: drawer.content),
              content.datasetId == datasetID else {
            throw DirectFailure.datasetUnavailable
        }
        let schema = try directDatasetSchema(content)
        let tableName = datasetTableName(datasetID)
        let predicate = try strictDirectPredicate(
            arguments["where"], tableName: tableName, schema: schema)
        let order = try strictDirectOrderBy(
            arguments["order_by"], tableName: tableName, schema: schema)
        let limit = Int(arguments["limit"]?.integerValue ?? 100)
        guard (1...1_000).contains(limit) else {
            throw JSONRPCError(code: JSONRPCErrorCode.invalidParams, message: "moot_dataset_query: limit must be between 1 and 1000")
        }
        let columns = try strictDirectColumns(arguments["columns"], schema: schema)
        let store = try await kit.datasetStore(for: handle)
        let rows = try await store.queryRows(
            id: datasetID, predicate: predicate, orderBy: order, limit: limit, offset: nil, columns: columns)
        var data: [String: JSONValue] = [
            "dataset_id": .string(datasetID.uuidString.lowercased()),
            "handle_memory_id": .string(drawer.id),
            "state": .string(String(describing: drawer.state)),
            "sensitivity": .string(String(describing: drawer.adjectiveSensitivity)),
            "rows_returned": .integer(Int64(rows.count)),
            "limit": .integer(Int64(limit)),
            "rows": .array(rows.map { row in .object(row.values.mapValues(Self.directJSONValue)) }),
        ]
        data["columns"] = .array(content.columns.map { .string($0.name) })
        data["handle_row_count"] = .integer(Int64(content.rowCount))
        return .object(data)
    }

    /// Interpret the schema captured with the authorized dataset handle. The
    /// selected v2 query path validates every referenced column and comparison
    /// type against this schema before constructing a storage predicate.
    private static func directDatasetSchema(
        _ content: DatasetHandleContent
    ) throws -> [String: DirectDatasetColumnKind] {
        var schema: [String: DirectDatasetColumnKind] = [:]
        for column in content.columns {
            try validateSQLIdentifier(column.name)
            guard schema[column.name] == nil else {
                throw JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: "moot_dataset_query: dataset schema contains duplicate column '\(column.name)'")
            }
            switch column.dataType.trimmingCharacters(in: .whitespacesAndNewlines).uppercased() {
            case "BOOL", "BOOLEAN": schema[column.name] = .bool
            case "INT", "INTEGER": schema[column.name] = .integer
            case "FLOAT", "REAL", "DOUBLE": schema[column.name] = .float
            default: schema[column.name] = .text
            }
        }
        guard !schema.isEmpty else {
            throw JSONRPCError(
                code: JSONRPCErrorCode.invalidParams,
                message: "moot_dataset_query: dataset schema is unavailable")
        }
        return schema
    }
}

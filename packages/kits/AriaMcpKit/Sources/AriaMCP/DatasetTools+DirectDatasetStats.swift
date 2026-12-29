// DatasetTools+DirectDatasetStats.swift
// The typed v2 lower for moot_dataset_stats.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    static func directDatasetStats(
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
        let requested = arguments["column"]?.stringValue
        if let requested { try validateSQLIdentifier(requested) }
        let columns: [String]
        if let requested {
            columns = [requested]
        } else {
            columns = (try? DatasetHandleContent.decode(from: drawer.content))?.columns.map(\.name) ?? []
        }
        let store = try await kit.datasetStore(for: handle)
        var stats: [String: JSONValue] = [:]
        for column in columns {
            let value = try await store.columnStats(id: datasetID, column: column)
            stats[column] = .object([
                "count": .integer(value.count),
                "distinct_count": .integer(value.distinctCount),
                "null_count": .integer(value.nullCount),
                "min": directJSONValue(value.min),
                "max": directJSONValue(value.max),
            ])
        }
        return .object([
            "dataset_id": .string(datasetID.uuidString.lowercased()),
            "handle_memory_id": .string(drawer.id),
            "stats": .object(stats),
        ])
    }
}

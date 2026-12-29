// DatasetTools+StrictDirectProjection.swift
// Strict order_by and column projection decoding for the v2 dataset query.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    static func strictDirectOrderBy(
        _ value: JSONValue?,
        tableName: String,
        schema: [String: DirectDatasetColumnKind]
    ) throws -> [OrderClause] {
        guard let value else { return [] }
        guard let values = value.arrayValue else {
            throw datasetQueryInvalid("order_by must be an array")
        }
        return try values.map { value in
            guard let object = value.objectValue,
                  AriaV2ArgumentDecoder.undeclaredKeys(object.keys, declared: ["col", "dir"]).isEmpty,
                  let columnName = object["col"]?.stringValue else {
                throw datasetQueryInvalid("order_by entries require col and optional dir")
            }
            do { try validateSQLIdentifier(columnName) } catch {
                throw datasetQueryInvalid("invalid order_by column")
            }
            guard schema[columnName] != nil else {
                throw datasetQueryInvalid("unknown order_by column")
            }
            let direction: OrderDirection
            switch object["dir"] {
            case nil, .some(.string("asc")): direction = .ascending
            case .some(.string("desc")): direction = .descending
            default: throw datasetQueryInvalid("order_by dir must be asc or desc")
            }
            return OrderClause(column: Column(table: tableName, name: columnName), direction: direction)
        }
    }

    static func strictDirectColumns(
        _ value: JSONValue?,
        schema: [String: DirectDatasetColumnKind]
    ) throws -> [String]? {
        guard let value else { return nil }
        guard let values = value.arrayValue else {
            throw datasetQueryInvalid("projection columns must be an array")
        }
        if values.isEmpty { return nil }
        return try values.map { value in
            guard let columnName = value.stringValue, !columnName.isEmpty else {
                throw datasetQueryInvalid("projection columns must be non-empty strings")
            }
            do { try validateSQLIdentifier(columnName) } catch {
                throw datasetQueryInvalid("invalid projection column")
            }
            guard schema[columnName] != nil else {
                throw datasetQueryInvalid("unknown projection column")
            }
            return columnName
        }
    }
}

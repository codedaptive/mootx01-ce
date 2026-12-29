// DatasetTools+StrictDirectPredicate.swift
// Strict predicate decoding for the v2 dataset query.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib

extension DatasetTools {

    static func strictDirectPredicate(
        _ value: JSONValue?,
        tableName: String,
        schema: [String: DirectDatasetColumnKind]
    ) throws -> StoragePredicate? {
        guard let value else { return nil }
        var nodes = 0
        return try strictDirectPredicate(
            value, tableName: tableName, schema: schema, depth: 1, nodes: &nodes)
    }

    private static func strictDirectPredicate(
        _ value: JSONValue,
        tableName: String,
        schema: [String: DirectDatasetColumnKind],
        depth: Int,
        nodes: inout Int
    ) throws -> StoragePredicate {
        guard depth <= 8 else { throw datasetQueryInvalid("predicate exceeds maximum depth") }
        nodes += 1
        guard nodes <= 128 else { throw datasetQueryInvalid("predicate exceeds maximum node count") }
        guard let object = value.objectValue else {
            throw datasetQueryInvalid("predicate values must be objects")
        }

        if object.count == 1, let children = object["and"]?.arrayValue {
            guard !children.isEmpty else { throw datasetQueryInvalid("predicate compound must not be empty") }
            return .and(try children.map {
                try strictDirectPredicate(
                    $0, tableName: tableName, schema: schema, depth: depth + 1, nodes: &nodes)
            })
        }
        if object.count == 1, let children = object["or"]?.arrayValue {
            guard !children.isEmpty else { throw datasetQueryInvalid("predicate compound must not be empty") }
            return .or(try children.map {
                try strictDirectPredicate(
                    $0, tableName: tableName, schema: schema, depth: depth + 1, nodes: &nodes)
            })
        }

        guard let columnName = object["col"]?.stringValue else {
            throw datasetQueryInvalid("comparison requires a column")
        }
        do { try validateSQLIdentifier(columnName) } catch {
            throw datasetQueryInvalid("invalid predicate column")
        }
        guard let columnKind = schema[columnName] else {
            throw datasetQueryInvalid("unknown predicate column")
        }
        guard let operation = object["op"]?.stringValue else {
            throw datasetQueryInvalid("comparison requires an operator")
        }
        let column = Column(table: tableName, name: columnName)
        if operation == "is_null" || operation == "is_not_null" {
            guard object.count == 2, object["val"] == nil else {
                throw datasetQueryInvalid("null predicate must contain only col and op")
            }
            return operation == "is_null" ? .isNull(column) : .isNotNull(column)
        }

        guard ["eq", "neq", "lt", "lte", "gt", "gte"].contains(operation),
              object.count == 3, let raw = object["val"] else {
            throw datasetQueryInvalid("comparison must contain only col, op, and val")
        }
        let typed = try strictDirectPredicateValue(raw, kind: columnKind, operation: operation)
        switch operation {
        case "eq": return .eq(column, typed)
        case "neq": return .neq(column, typed)
        case "lt": return .lt(column, typed)
        case "lte": return .lte(column, typed)
        case "gt": return .gt(column, typed)
        case "gte": return .gte(column, typed)
        default: preconditionFailure("operation was validated above")
        }
    }

    private static func strictDirectPredicateValue(
        _ value: JSONValue,
        kind: DirectDatasetColumnKind,
        operation: String
    ) throws -> TypedValue {
        switch (kind, value) {
        case (.bool, .bool(let value)) where operation == "eq" || operation == "neq":
            return .bool(value)
        case (.integer, .integer(let value)):
            return .int(value)
        case (.float, .integer(let value)):
            // Rounding through Double changes comparisons for integers above 2^53.
            return .int(value)
        case (.float, .double(let value)):
            return .float(value)
        case (.text, .string(let value)):
            return .text(value)
        case (.bool, _):
            throw datasetQueryInvalid("boolean columns permit only boolean eq or neq predicates")
        case (.integer, _):
            throw datasetQueryInvalid("integer columns require an integer comparison value")
        case (.float, _):
            throw datasetQueryInvalid("numeric columns require a numeric comparison value")
        case (.text, _):
            throw datasetQueryInvalid("text columns require a string comparison value")
        }
    }
}

// RowOp.swift
//
// Internal row operation type for the incremental sync transaction.

import PersistenceKit

/// A row operation to apply during the incremental sync transaction.
enum RowOp: Sendable {
    case upsert(table: String, primaryKey: [String], values: [String: TypedValue])
    case delete(table: String, predicate: StoragePredicate)
}

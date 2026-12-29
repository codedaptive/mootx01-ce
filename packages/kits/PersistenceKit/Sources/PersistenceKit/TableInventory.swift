// TableInventory.swift
//
// The inventory of one table, captured by `DatabaseInventory.capture`.

import Foundation
import SubstrateTypes

/// Inventory of one table: its live row count and deterministic content fold.
public struct TableInventory: Sendable, Equatable {
    public let table: String
    public let rowCount: Int
    /// Order-independent FNV-1a 64 fold over canonical row encodings,
    /// lowercase hex. Two captures are equal iff the table holds the
    /// same multiset of rows (up to FNV collision odds).
    public let contentFold: String

    public init(table: String, rowCount: Int, contentFold: String) {
        self.table = table
        self.rowCount = rowCount
        self.contentFold = contentFold
    }
}

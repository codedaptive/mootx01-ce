// TableDeclaration+TemporalValidity.swift
//
// The temporal-role columns of a table declaration.

import Foundation

public extension TableDeclaration {
    /// Returns the column name tagged with `.createdHlc` role, if any.
    var createdHlcColumn: String? {
        columns.first(where: { $0.role == .createdHlc })?.name
    }

    /// Returns the column name tagged with `.tombstonedHlc` role, if any.
    var tombstonedHlcColumn: String? {
        columns.first(where: { $0.role == .tombstonedHlc })?.name
    }

    /// True when the table declares a `.createdHlc` column (a tombstone
    /// column is not required) and can participate in as-of filtering.
    var supportsAsOfFilter: Bool {
        createdHlcColumn != nil
    }
}

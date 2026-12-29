// Column.swift
//
// Column reference: (table, name) pair used in predicates and
// queries. Comparable for stable ordering in test fixtures.

import Foundation
import SubstrateTypes

public struct Column: Sendable, Hashable, Comparable {
    public let table: String
    public let name: String

    public init(table: String, name: String) {
        self.table = table
        self.name = name
    }

    public static func < (lhs: Column, rhs: Column) -> Bool {
        if lhs.table != rhs.table { return lhs.table < rhs.table }
        return lhs.name < rhs.name
    }
}

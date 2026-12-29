// TableNameRegistrationFixtures.swift
//
// The C2 table builder of InMemoryTableNameRegistrationTests: a valid table whose
// columns a C2 case varies one at a time.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

extension InMemoryTableNameRegistrationTests {

    /// A valid table `name` whose columns are `id` followed by `columns`, all
    /// text. Each C2 case varies one identifier and keeps the rest valid.
    func table(_ name: String, columns: [String]) -> TableDeclaration {
        TableDeclaration(
            name: name,
            columns: [ColumnDeclaration.text("id")] + columns.map { ColumnDeclaration.text($0) },
            primaryKey: ["id"])
    }
}

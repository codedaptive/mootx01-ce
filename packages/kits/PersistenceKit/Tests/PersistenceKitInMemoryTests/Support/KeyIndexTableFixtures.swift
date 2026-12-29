// KeyIndexTableFixtures.swift
//
// The extra table declarations of InMemoryKeyIndexTests: `items`, `labels` and `nums` for the
// equivalence cases, and `slugs` for the upsert case.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryKeyIndexTests {

    // MARK: - Table declarations for the equivalence cases

    func itemsTable() -> TableDeclaration {
        TableDeclaration(name: "items", columns: [.uuid("id"), .text("name")], primaryKey: ["id"])
    }

    func labelsTable() -> TableDeclaration {
        TableDeclaration(name: "labels", columns: [.text("id"), .text("name")], primaryKey: ["id"])
    }

    func numsTable() -> TableDeclaration {
        TableDeclaration(name: "nums", columns: [.int("id"), .int("v")], primaryKey: ["id"])
    }

    // MARK: - Table declaration for the upsert case

    /// `slugs`: the upsert conflicts on `slug`, which is declared unique, as
    /// SQLite's ON CONFLICT (slug) needs. InMemory indexes the constrained
    /// column, so the conflict lookup reaches the row through the index, but
    /// does not enforce the constraint.
    func slugsTable() -> TableDeclaration {
        TableDeclaration(
            name: "slugs",
            columns: [.text("id"), .text("slug")],
            primaryKey: ["id"],
            uniqueConstraints: [["slug"]]
        )
    }
}

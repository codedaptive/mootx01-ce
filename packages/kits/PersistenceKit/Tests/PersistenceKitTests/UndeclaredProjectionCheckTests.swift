// UndeclaredProjectionCheckTests.swift
//
// Pins the pure check validateProjectedColumns (PERSISTENCEKIT_SPEC I-3b, S-190)
// through the public function, on the vectors V1 to V9 of the S-190 contract.
// The Rust port runs the same vectors, so the two ports agree on every answer.
//
// The check runs in a fixed order. An empty column list returns at once (S-171).
// Then the table name and every column name are identifier-checked, in caller
// order, before any declaration check. A nil declaration returns with no error.
// Last, the first column, in caller order, that the declaration does not name is
// refused with `undeclaredColumn`.

import Foundation
import PersistenceKit
import Testing

@Suite("UndeclaredProjection pure check")
struct UndeclaredProjectionCheckTests {

    /// The declared column names of the table `items` in every vector.
    private static let declared: Set<String> = ["id", "label"]

    // MARK: - V1 to V4: the declaration check

    /// V1: the undeclared column is refused, and the error names its table and column.
    @Test("V1: [id, ghost] against {id, label} is undeclaredColumn(items, ghost)")
    func v1UndeclaredColumnIsRefusedWithItsTableAndName() {
        #expect(throws: StorageError.undeclaredColumn(table: "items", column: "ghost")) {
            try validateProjectedColumns(table: "items", columns: ["id", "ghost"], declared: Self.declared)
        }
    }

    /// V2: a malformed name is an identifier error, and it wins over a later undeclared name.
    @Test("V2: [bad-name, ghost] is invalidIdentifier(bad-name)")
    func v2MalformedColumnIsInvalidIdentifierBeforeTheDeclarationCheck() {
        #expect(throws: StorageError.invalidIdentifier(name: "bad-name")) {
            try validateProjectedColumns(table: "items", columns: ["bad-name", "ghost"], declared: Self.declared)
        }
    }

    /// V3: identifiers are checked before declarations, even when the undeclared name comes first.
    @Test("V3: [ghost, bad-name] is invalidIdentifier(bad-name), identifiers first")
    func v3IdentifierChecksRunBeforeAnyDeclarationCheck() {
        #expect(throws: StorageError.invalidIdentifier(name: "bad-name")) {
            try validateProjectedColumns(table: "items", columns: ["ghost", "bad-name"], declared: Self.declared)
        }
    }

    /// V4: with two undeclared names, the first in caller order is the one reported.
    @Test("V4: [ghost, phantom] is undeclaredColumn(items, ghost), first in caller order")
    func v4FirstUndeclaredColumnInCallerOrderIsRefused() {
        #expect(throws: StorageError.undeclaredColumn(table: "items", column: "ghost")) {
            try validateProjectedColumns(table: "items", columns: ["ghost", "phantom"], declared: Self.declared)
        }
    }

    // MARK: - V5 and V6: no check where there is nothing to check

    /// V5: an empty column list is a full read, so it passes whatever the table
    /// name is and whatever the declaration is. The table here is malformed.
    @Test("V5: an empty column list passes with no declaration, even for table bad-table")
    func v5EmptyColumnListIsAFullReadWithNoCheck() throws {
        try validateProjectedColumns(table: "items", columns: [], declared: nil)
        try validateProjectedColumns(table: "bad-table", columns: [], declared: nil)
    }

    /// V6: a table with no declaration is not refused for its column names.
    @Test("V6: [ghost] with no declaration passes")
    func v6UndeclaredTableIsNotRefusedByTheColumnCheck() throws {
        try validateProjectedColumns(table: "items", columns: ["ghost"], declared: nil)
    }

    // MARK: - V7 and V8: identifiers on a declared table, and a declared-only read

    /// V7: a malformed table name is refused before the column list is looked at.
    @Test("V7: table bad-table with [id] is invalidIdentifier(bad-table)")
    func v7MalformedTableNameIsInvalidIdentifier() {
        #expect(throws: StorageError.invalidIdentifier(name: "bad-table")) {
            try validateProjectedColumns(table: "bad-table", columns: ["id"], declared: Self.declared)
        }
    }

    /// V8: a declared-only read passes, in any caller order.
    @Test("V8: [label, id] against {id, label} passes")
    func v8DeclaredColumnsInAnyOrderPass() throws {
        try validateProjectedColumns(table: "items", columns: ["label", "id"], declared: Self.declared)
    }

    // MARK: - V9: the message text

    /// The text both ports render for the refusal of `ghost` on `items`.
    private static let pinnedText = "projected read refused: table items does not declare column ghost"

    /// V9: the error the check throws renders as the pinned text both ports render.
    @Test("V9: the refusal the check throws renders as the pinned text")
    func v9RefusalTextIsThePinnedMessage() {
        do {
            try validateProjectedColumns(table: "items", columns: ["id", "ghost"], declared: Self.declared)
            Issue.record("the check did not refuse ghost")
        } catch {
            #expect(String(describing: error) == Self.pinnedText)
        }
    }

    /// V9b: a constructed `undeclaredColumn` case displays as the pinned text.
    @Test("V9b: String(describing:) of undeclaredColumn(items, ghost) is the pinned text")
    func v9bVariantDisplaysThePinnedText() {
        #expect(String(describing: StorageError.undeclaredColumn(table: "items", column: "ghost")) == Self.pinnedText)
    }

    // MARK: - Supplementary: identifiers are checked when there is no declaration

    /// The identifier checks run before the nil-declaration return, so a malformed
    /// column name is refused even for a table with no declaration (C2 steps 3 and 4).
    @Test("a malformed column is refused even with no declaration")
    func malformedColumnIsRefusedWithNoDeclaration() {
        #expect(throws: StorageError.invalidIdentifier(name: "bad-name")) {
            try validateProjectedColumns(table: "items", columns: ["bad-name"], declared: nil)
        }
    }

    /// A malformed table name is refused even with no declaration (C2 steps 2 and 4).
    @Test("a malformed table is refused even with no declaration")
    func malformedTableIsRefusedWithNoDeclaration() {
        #expect(throws: StorageError.invalidIdentifier(name: "bad-table")) {
            try validateProjectedColumns(table: "bad-table", columns: ["id"], declared: nil)
        }
    }
}

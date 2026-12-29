// PrimaryKeyLetterCaseParityTests.swift
//
// A stored id is the exact text written, in every backend.
// SQLite keeps a TEXT primary key under BINARY collation, so two ids that
// differ only in letter case are two rows; shipped estates hold both spellings
// (uppercase and lowercase UUID text). The in-memory backend must give the same
// stored rows for the same writes.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("A primary key is its exact text in the in-memory and SQLite backends", .persistenceScratchDirectory)
struct PrimaryKeyLetterCaseParityTests {
    static let schema = SchemaDeclaration(
        kitID: "LetterCaseKit", version: 1,
        tables: [TableDeclaration(name: "widgets", columns: [.text("id"), .text("note")], primaryKey: ["id"]),
                 TableDeclaration(name: "gadgets", columns: [.text("id"), .text("note"), .text("extra", nullable: true)],
                                  primaryKey: ["id"])],
        indices: [], migrations: [])

    static let upper = "2A691720-47C1-5315-BB2E-254154ADBE43"
    static let lower = upper.lowercased()

    func backends() async throws -> [(String, any Storage)] {
        let sqlite = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: PersistenceScratchDirectory.url("test.sqlite"), busyTimeout: 5.0)))
        let memory = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await sqlite.open(schema: Self.schema)
        try await memory.open(schema: Self.schema)
        return [("sqlite", sqlite), ("in-memory", memory)]
    }

    /// The stored rows as (id, note), sorted by id bytes.
    func stored(_ storage: any Storage) async throws -> [[String]] {
        try await storage.rowStore.query(table: "widgets", where: nil).map { row -> [String] in
            guard case .text(let id)? = row["id"], case .text(let note)? = row["note"] else { return [] }
            return [id, note]
        }.sorted { Array($0[0].utf8).lexicographicallyPrecedes(Array($1[0].utf8)) }
    }

    @Test func upsertsUnderBothSpellingsKeepTwoRowsInBothBackends() async throws {
        for (name, storage) in try await backends() {
            let rows = storage.rowStore
            _ = try await rows.upsert(table: "widgets", values: ["id": .text(Self.upper), "note": .text("upper")],
                                      conflictColumns: ["id"])
            _ = try await rows.upsert(table: "widgets", values: ["id": .text(Self.lower), "note": .text("lower")],
                                      conflictColumns: ["id"])
            // The same spelling again updates its own row only.
            _ = try await rows.upsert(table: "widgets", values: ["id": .text(Self.lower), "note": .text("lower 2")],
                                      conflictColumns: ["id"])
            #expect(try await stored(storage) == [[Self.upper, "upper"], [Self.lower, "lower 2"]], "\(name)")
        }
    }

    @Test func insertUnderTheOtherSpellingIsANewRowAndTheSameSpellingIsADuplicate() async throws {
        for (name, storage) in try await backends() {
            let rows = storage.rowStore
            _ = try await rows.insert(table: "widgets", values: ["id": .text(Self.upper), "note": .text("upper")])
            _ = try await rows.insert(table: "widgets", values: ["id": .text(Self.lower), "note": .text("lower")])
            await #expect(throws: StorageError.self, "\(name)") {
                _ = try await rows.insert(table: "widgets", values: ["id": .text(Self.lower), "note": .text("again")])
            }
            #expect(try await stored(storage) == [[Self.upper, "upper"], [Self.lower, "lower"]], "\(name)")
        }
    }

    /// A `.uuid` id is stored as its uppercase text, so a later `.text` write
    /// of that text is the same row, and its lowercase text another row.
    @Test func aUUIDValueIsTheRowOfItsUppercaseText() async throws {
        let id = UUID(uuidString: Self.upper)!
        for (name, storage) in try await backends() {
            let rows = storage.rowStore
            _ = try await rows.insert(table: "widgets", values: ["id": .uuid(id), "note": .text("uuid")])
            _ = try await rows.upsert(table: "widgets", values: ["id": .text(Self.upper), "note": .text("text")],
                                      conflictColumns: ["id"])
            _ = try await rows.upsert(table: "widgets", values: ["id": .text(Self.lower), "note": .text("lower")],
                                      conflictColumns: ["id"])
            #expect(try await stored(storage) == [[Self.upper, "text"], [Self.lower, "lower"]], "\(name)")
        }
    }
    /// A `.uuid` and its uppercase text are one stored value, as SQLite stores
    /// a `.uuid`: an upsert of the `.uuid` over the row keyed by the text merges
    /// into it (the column it does not name keeps its value), and a `.uuid` or
    /// uppercase-text operand finds the row while the lowercase text does not.
    @Test func aUUIDAndItsTextAreOneStoredValueInBothBackends() async throws {
        let id = UUID(uuidString: Self.upper)!
        let column = Column(table: "gadgets", name: "id")
        for (name, storage) in try await backends() {
            let rows = storage.rowStore
            _ = try await rows.insert(table: "gadgets", values: ["id": .text(Self.upper), "note": .text("text"),
                                                                 "extra": .text("kept")])
            _ = try await rows.upsert(table: "gadgets", values: ["id": .uuid(id), "note": .text("uuid")],
                                      conflictColumns: ["id"])
            let stored = try await rows.query(table: "gadgets", where: nil)
            #expect(stored.count == 1, "\(name)")
            #expect(stored.first?["note"] == .text("uuid"), "\(name)")
            #expect(stored.first?["extra"] == .text("kept"), "\(name)")
            #expect(try await rows.query(table: "gadgets", where: .eq(column, .uuid(id))).count == 1, "\(name)")
            #expect(try await rows.query(table: "gadgets", where: .eq(column, .text(Self.upper))).count == 1, "\(name)")
            #expect(try await rows.query(table: "gadgets", where: .in(column, [.uuid(id)])).count == 1, "\(name)")
            #expect(try await rows.query(table: "gadgets", where: .eq(column, .text(Self.lower))).isEmpty, "\(name)")
            // A row written as the .uuid is found by its uppercase text too.
            let other = UUID()
            _ = try await rows.insert(table: "gadgets", values: ["id": .uuid(other), "note": .text("other")])
            #expect(try await rows.query(table: "gadgets", where: .eq(column, .text(other.uuidString))).count == 1, "\(name)")
            #expect(try await rows.update(table: "gadgets", values: ["note": .text("updated")],
                                          where: .eq(column, .uuid(other))) == 1, "\(name)")
        }
    }
}

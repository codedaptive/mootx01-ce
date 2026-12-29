// MigrateFailureCheckFixtures.swift
//
// The store and the state checks of MigrateFailureDeclarationsInMemoryTests: the
// seeded base layout, and what a refused or failed migrate must leave. The
// suite and its layouts are in MigrateFailureDeclarationsTests.swift.

import Foundation
import PersistenceKit
@testable import PersistenceKitInMemory
import Testing

extension MigrateFailureDeclarationsInMemoryTests {

    func makeStorage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }

    /// Opens version 1 and writes one `records` row, so the failing hop runs
    /// against data. Returns the row's key so a test can update the same row.
    @discardableResult
    func openBase(_ storage: InMemoryStorage) async throws -> UUID {
        try await storage.open(schema: Self.baseLayout())
        let id = UUID()
        _ = try await storage.rowStore.insert(table: "records", values: [
            "id": .uuid(id), "name": .text("seed"),
        ])
        return id
    }

    /// The declarations and version after a refused or failed migrate. Only
    /// `records` exists, with the base layout, the owner's recorded declaration is
    /// still the one open(schema:) stored, and the stored version is 1.
    func expectDeclarationsUnchanged(_ storage: InMemoryStorage) async throws {
        let state = await storage.stateActor.state
        #expect(Set(state.tables.keys) == ["records"],
                "the table set must not gain a table (have \(state.tables.keys.sorted()))")
        #expect(state.tables["records"]?.declaration.columns.map(\.name) == ["id", "name"],
                "records must keep the base layout")
        #expect(state.schemaDeclaration?.kitID == Self.kitID,
                "the owner's recorded declaration must stay the owner's")
        #expect(state.schemaDeclaration?.version == 1,
                "the owner's recorded declaration must stay at version 1")
        #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 1,
                "the stored version must stay at 1")
    }

    /// An insert into `side_table` is refused after a failed first hop: the table
    /// the migrate declared for the first time must not exist.
    func expectSideTableRefused(_ storage: InMemoryStorage) async {
        await #expect(throws: (any Error).self,
                      "side_table must not exist after the failed first hop, so an insert into it must throw") {
            _ = try await storage.rowStore.insert(table: "side_table", values: [
                "id": .uuid(UUID()), "note": .text("n"),
            ])
        }
    }

    /// The state after a later hop failed (S-89): the stored version is the last
    /// committed hop's, `records` carries the committed `ref_id` and not the failed
    /// hop's `score` or `tag`, `linked` exists, and both take typed UUIDs.
    func expectCommittedHopKept(_ storage: InMemoryStorage, seeded id: UUID) async throws {
        let state = await storage.stateActor.state
        #expect(Set(state.tables.keys) == ["records", "linked"],
                "the table set must hold records and linked (have \(state.tables.keys.sorted()))")
        #expect(state.tables["records"]?.declaration.columns.map(\.name) == ["id", "name", "ref_id"],
                "records must carry the committed ref_id, and not the failed hop's score or tag")
        #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 2,
                "the stored version must be the last committed hop's, 2")

        let linkedID = UUID()
        _ = try await storage.rowStore.insert(table: "linked", values: [
            "id": .uuid(linkedID), "ref_id": .uuid(Self.refID),
        ])
        let linked = try await storage.rowStore.query(
            table: "linked", where: .eq(Column(table: "linked", name: "id"), .uuid(linkedID)))
        #expect(linked.first?["ref_id"] == .uuid(Self.refID),
                "linked.ref_id must read back as a typed UUID")

        let key = Column(table: "records", name: "id")
        let updated = try await storage.rowStore.update(
            table: "records", values: ["ref_id": .uuid(Self.refID)], where: .eq(key, .uuid(id)))
        #expect(updated == 1, "the seeded records row must take the committed ref_id")
        let record = try await storage.rowStore.query(table: "records", where: .eq(key, .uuid(id)))
        #expect(record.first?["ref_id"] == .uuid(Self.refID),
                "records.ref_id must read back as a typed UUID")
        #expect(record.first?["score"] == nil, "the failed hop's score must not survive")
        #expect(record.first?["tag"] == nil, "the failed hop's tag must not survive")
    }
}

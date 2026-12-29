import Foundation
import PersistenceKit
@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLMigrateFailureDeclarationsTests {
    func withStorage(_ url: String, _ body: (PostgreSQLStorage) async throws -> Void) async throws {
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 2)))
        do {
            try await body(storage)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }

    func tables(in url: String) async throws -> [String] {
        try await PostgreSQLTestDatabase.strings("""
            SELECT table_schema::text || '.' || table_name::text
            FROM information_schema.tables
            WHERE table_schema NOT IN ('pg_catalog', 'information_schema')
            ORDER BY 1
            """, in: url)
    }

    func seedRecord(_ storage: PostgreSQLStorage) async throws -> UUID {
        let id = UUID()
        _ = try await storage.rowStore.insert(table: "records", values: [
            "id": .uuid(id), "name": .text("seed"),
        ])
        return id
    }

    func expectDeclarationsUnchanged(
        _ storage: PostgreSQLStorage, url: String, before: [String]
    ) async throws {
        let schema = await storage.backend.schemaDeclaration
        #expect(schema?.kitID == Self.kitID, "the merged declaration must keep the owner's kit id")
        #expect(schema?.tables.map(\.name) == ["records"],
                "the merged declaration must not gain a table (have \(schema?.tables.map(\.name) ?? []))")
        #expect(schema?.tables.first?.columns.map(\.name) == ["id", "name"],
                "records must keep the base layout")
        #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 1,
                "the stored version must stay at 1")
        #expect(try await tables(in: url) == before,
                "the failed or refused migrate must leave the database's tables as they were")
    }

    func expectSideTableRefused(_ storage: PostgreSQLStorage) async {
        await #expect(throws: (any Error).self,
                      "side_table must not exist after the failed first hop, so an insert into it must throw") {
            _ = try await storage.rowStore.insert(table: "side_table", values: [
                "id": .uuid(UUID()), "note": .text("n"),
            ])
        }
    }

    func expectCommittedHopKept(_ storage: PostgreSQLStorage, seeded id: UUID) async throws {
        let schema = await storage.backend.schemaDeclaration
        let records = schema?.tables.first { $0.name == "records" }
        #expect(records?.columns.map(\.name) == ["id", "name", "ref_id"],
                "the merged declaration must list records with the committed ref_id (have \(records?.columns.map(\.name) ?? []))")
        #expect(schema?.tables.contains(where: { $0.name == "linked" }) == true,
                "the merged declaration must contain linked (have \(schema?.tables.map(\.name) ?? []))")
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

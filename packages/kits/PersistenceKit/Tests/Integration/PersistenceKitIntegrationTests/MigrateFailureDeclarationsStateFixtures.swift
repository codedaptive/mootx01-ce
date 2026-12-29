@testable import PersistenceKitSchemaMigrationsTestSupport
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension MigrateFailureDeclarationsSQLiteTests {

    func seedRecord(_ storage: SQLiteStorage) async throws -> UUID {
        let id = UUID()
        _ = try await storage.rowStore.insert(table: "records", values: [
            "id": .uuid(id), "name": .text("seed"),
        ])
        return id
    }

    func expectFirstHopFailureKeptDeclarations(_ storage: SQLiteStorage) async throws {
        await expectSideTableRefused(storage)
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.kitID) == 1,
                "the stored version must stay at 1 after the failed first hop")
        await expectRegistryHoldsBaseLayout(storage)
    }

    func expectCommittedHopKept(_ storage: SQLiteStorage, seeded id: UUID) async throws {
        #expect(try await storage.currentSchemaVersion(for: MigrationLayouts.kitID) == 2,
                "the stored version must be the last committed hop's, 2")

        let linkedID = UUID()
        _ = try await storage.rowStore.insert(table: "linked", values: [
            "id": .uuid(linkedID), "ref_id": .uuid(MigrationLayouts.refID),
        ])
        let linked = try await storage.rowStore.query(
            table: "linked", where: .eq(Column(table: "linked", name: "id"), .uuid(linkedID)))
        #expect(linked.first?["ref_id"] == .uuid(MigrationLayouts.refID),
                "linked.ref_id must read back as a typed UUID")

        let key = Column(table: "records", name: "id")
        let updated = try await storage.rowStore.update(
            table: "records", values: ["ref_id": .uuid(MigrationLayouts.refID)], where: .eq(key, .uuid(id)))
        #expect(updated == 1, "the seeded records row must take the committed ref_id")
        let record = try await storage.rowStore.query(table: "records", where: .eq(key, .uuid(id)))
        #expect(record.first?["ref_id"] == .uuid(MigrationLayouts.refID),
                "records.ref_id must read back as a typed UUID")
        #expect(record.first?["score"] == nil, "the failed hop's score must not survive")
        #expect(record.first?["tag"] == nil, "the failed hop's tag must not survive")

        await expectCommittedRegistry(storage)
    }

    func expectRecordsStillOwnedByOwner(_ storage: SQLiteStorage) async {
        do {
            try await storage.open(schema: Self.emptyProbe)
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "MigrateProbe", version: 1, tables: [MigrationLayouts.changedRecords]))
            Issue.record("the registry must still hold MigrateOwner's records declaration, so a kit declaring another layout must be refused")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail.contains("from \(MigrationLayouts.kitID) and MigrateProbe"),
                    "the refusal must name \(MigrationLayouts.kitID) as the owner (\(detail))")
        } catch {
            Issue.record("expected a constraintViolation from the owner probe, got \(error)")
        }
    }

    func expectRedeclaredRegistry(_ storage: SQLiteStorage) async {
        do {
            try await storage.open(schema: Self.emptyProbe)
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "MigrateProbe", version: 1, tables: [MigrationLayouts.changedRecords]))
        } catch {
            Issue.record("the registry must hold the re-declared records layout, so a kit declaring it must be accepted; got \(error)")
        }
        do {
            try await storage.migrate(to: SchemaDeclaration(
                kitID: "MigrateProbe", version: 1, tables: [MigrationLayouts.baseRecords]))
            Issue.record("the registry must not hold the base records layout after the re-declaration, so a kit declaring it must be refused")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail.contains("from \(MigrationLayouts.kitID) and MigrateProbe"),
                    "the refusal must name \(MigrationLayouts.kitID) as the owner (\(detail))")
        } catch {
            Issue.record("expected a constraintViolation from the base-layout probe, got \(error)")
        }
    }

    func expectRedeclaredTypedRead(_ storage: SQLiteStorage, at url: URL) async throws {
        let columns = try rawNames(at: url, MigrationLayouts.recordsColumns)
        #expect(columns == ["id", "name", "ref_id"],
                "records must be on disk at the re-declared layout (have \(columns))")
        let id = UUID()
        _ = try await storage.rowStore.insert(table: "records", values: [
            "id": .uuid(id), "name": .text("n"), "ref_id": .uuid(MigrationLayouts.refID),
        ])
        let key = Column(table: "records", name: "id")
        let rows = try await storage.rowStore.query(table: "records", where: .eq(key, .uuid(id)))
        #expect(rows.first?["ref_id"] == .uuid(MigrationLayouts.refID),
                "records.ref_id must read back as a typed UUID after the re-declaration")
    }
}

import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

struct PostgreSQLMigrateFailureDeclarationsTests {


    @Test("V1 PostgreSQL ladder hole outside a transaction leaves declarations",
          .freshPostgreSQLDatabase)
    func postgresLadderHoleOutsideTransactionLeavesDeclarations() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: Self.baseLayout())
            let before = try await tables(in: url)
            do {
                try await migrateSchema(of: storage, to: Self.holeLayout(), admission: mintSchemaUpgradeAdmission())
                Issue.record("a migrate with no hop from the stored version must be refused")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 1, "the refusal must name the stored version 1")
            } catch {
                Issue.record("expected the ladder-hole refusal, got \(error)")
            }
            try await expectDeclarationsUnchanged(storage, url: url, before: before)
        }
    }

    @Test("V2 PostgreSQL failed hop outside a transaction leaves declarations",
          .freshPostgreSQLDatabase)
    func postgresFailedHopOutsideTransactionLeavesDeclarations() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: Self.baseLayout())
            _ = try await seedRecord(storage)
            let before = try await tables(in: url)
            do {
                try await migrateSchema(of: storage, to: Self.failingLayout(), admission: mintSchemaUpgradeAdmission())
                Issue.record("a hop whose second operation fails must throw")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 2, "the failed hop is the 1 to 2 hop, so the error names version 2 (\(version))")
            } catch {
                Issue.record("expected migrationFailed from the failed hop, got \(error)")
            }
            try await expectDeclarationsUnchanged(storage, url: url, before: before)
        }
    }


    @Test("T1 PostgreSQL failed first hop outside a transaction drops the new table",
          .freshPostgreSQLDatabase)
    func postgresFailedFirstHopOutsideTransactionDropsNewTable() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: Self.baseLayout())
            _ = try await seedRecord(storage)
            let before = try await tables(in: url)
            do {
                try await migrateSchema(of: storage, to: Self.firstHopFailingLayout(), admission: mintSchemaUpgradeAdmission())
                Issue.record("a first hop whose second operation fails must throw")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 2, "the failed hop is the 1 to 2 hop, so the error names version 2 (\(version))")
            } catch {
                Issue.record("expected migrationFailed from the failed first hop, got \(error)")
            }
            await expectSideTableRefused(storage)
            try await expectDeclarationsUnchanged(storage, url: url, before: before)
        }
    }

    @Test("T1c PostgreSQL failed first hop caught then committed drops the new table",
          .freshPostgreSQLDatabase)
    func postgresFailedFirstHopCaughtThenCommittedDropsNewTable() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: Self.baseLayout())
            _ = try await seedRecord(storage)
            let before = try await tables(in: url)
            try await storage.transaction { _ in
                do {
                    try await migrateSchema(of: storage, to: Self.firstHopFailingLayout(), admission: mintSchemaUpgradeAdmission())
                    Issue.record("a first hop whose second operation fails must throw")
                } catch StorageError.migrationFailed(let version, _) {
                    #expect(version == 2, "the failed hop is the 1 to 2 hop, so the error names version 2 (\(version))")
                } catch {
                    Issue.record("expected migrationFailed from the failed first hop, got \(error)")
                }
            }
            await expectSideTableRefused(storage)
            try await expectDeclarationsUnchanged(storage, url: url, before: before)
        }
    }


    @Test("T2 PostgreSQL later hop failure outside a transaction keeps the committed layout",
          .freshPostgreSQLDatabase)
    func postgresLaterHopFailureOutsideTransactionKeepsCommittedLayout() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: Self.baseLayout())
            let seeded = try await seedRecord(storage)
            do {
                try await migrateSchema(of: storage, to: Self.laterHopFailingLayout(), admission: mintSchemaUpgradeAdmission())
                Issue.record("a later hop whose second operation fails must throw")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 3, "the failed hop is the 2 to 3 hop, so the error names version 3 (\(version))")
            } catch {
                Issue.record("expected migrationFailed from the later hop, got \(error)")
            }
            try await expectCommittedHopKept(storage, seeded: seeded)
        }
    }

    @Test(.freshPostgreSQLDatabase)
    func postgresLaterHopFailureOnReopenedEstateKeepsCommittedLayout() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        var seeded = UUID()
        try await withStorage(url) { first in
            try await first.open(schema: Self.baseLayout())
            seeded = try await seedRecord(first)
        }
        try await withStorage(url) { reopened in
            do {
                try await migrateSchema(of: reopened, to: Self.laterHopFailingLayout(), admission: mintSchemaUpgradeAdmission())
                Issue.record("the 2 to 3 hop must fail on the reopened estate")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 3)
            }
            let schema = await reopened.backend.schemaDeclaration
            #expect(schema?.tables.first { $0.name == "records" }?.columns.map(\.name)
                    == ["id", "name", "ref_id"], "reopened records must register only committed columns")
            let rows = try await reopened.rowStore.query(table: "records")
            #expect(rows.count == 1)
            #expect(rows.first?["id"] == .uuid(seeded))
            #expect(rows.first?["name"] == .text("seed"))
            #expect(rows.first?["score"] == nil)
            #expect(rows.first?["tag"] == nil)
            try await expectCommittedHopKept(reopened, seeded: seeded)
            let physicalColumns = try await PostgreSQLTestDatabase.strings("""
                SELECT column_name::text FROM information_schema.columns
                WHERE table_schema = '\(PostgreSQLStorage.estateSchemaName)' AND table_name = 'records'
                ORDER BY ordinal_position
                """, in: url)
            #expect(physicalColumns == ["id", "name", "ref_id"])
        }
    }
}

import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
@testable import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLMigrateFailureDeclarationsTests {
    @Test("K-643 (a) PostgreSQL nil-start target whose later hop fails registers the committed layout",
          .freshPostgreSQLDatabase)
    func postgresNilStartLaterHopFailureRegistersCommittedLayout() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await withStorage(url) { seeder in
            try await seeder.open(schema: Self.seedLayout())
            _ = try await seedRecord(seeder)
        }
        try await withStorage(url) { storage in
            do {
                try await migrateSchema(of: storage, to: Self.nilStartLayout(), admission: mintSchemaUpgradeAdmission())
                Issue.record("hop 2 to 3 must fail: tag cannot be added NOT NULL with no default to a populated records")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 3, "the failed hop is the 2 to 3 hop, so the error names version 3 (\(version))")
            } catch {
                Issue.record("expected migrationFailed from the 2 to 3 hop, got \(error)")
            }
            #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 2,
                    "the ledger must hold the last committed hop's version, 2")
            let schema = await storage.backend.schemaDeclaration
            #expect(schema?.version == 3, "the registry must hold the target version, 3 (have \(schema?.version ?? -1))")
            #expect(schema?.kitID == Self.kitID,
                    "the registry must hold the target kit id, \(Self.kitID) (have \(schema?.kitID ?? ""))")
            #expect(schema?.indices.map(\.name) == ["records_name_idx"],
                    "the registry must hold the target indices (have \(schema?.indices.map(\.name) ?? []))")
            #expect(Self.ladder(schema?.migrations ?? []) == ["0->1", "1->2", "2->3"],
                    "the registry must hold the target ladder (have \(Self.ladder(schema?.migrations ?? [])))")
            let registered = schema?.tables.first { $0.name == "records" }?.columns.map(\.name)
            #expect(registered == ["id", "name", "ref_id"],
                    "records must register the hop-1 layout, with no hop-3 column (have \(registered ?? []))")
            let physical = try await PostgreSQLTestDatabase.strings("""
                SELECT column_name::text FROM information_schema.columns
                WHERE table_schema = '\(PostgreSQLStorage.estateSchemaName)' AND table_name = 'records'
                ORDER BY ordinal_position
                """, in: url)
            #expect(physical == ["id", "name", "ref_id"],
                    "the failed hop must leave no hop-3 column on disk (have \(physical))")
        }
    }

    @Test("K-643 (b) PostgreSQL nil-start target with every hop committing registers the target layout",
          .freshPostgreSQLDatabase)
    func postgresNilStartSuccessRegistersTargetLayout() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await withStorage(url) { seeder in
            try await seeder.open(schema: SchemaDeclaration(kitID: "bootstrap", version: 1, tables: []))
        }
        try await withStorage(url) { storage in
            try await migrateSchema(of: storage, to: Self.nilStartLayout(), admission: mintSchemaUpgradeAdmission())
            #expect(try await storage.currentSchemaVersion(for: Self.kitID) == 3,
                    "the ledger must hold the target version, 3")
            let schema = await storage.backend.schemaDeclaration
            #expect(schema?.version == 3, "the registry must hold the target version, 3 (have \(schema?.version ?? -1))")
            #expect(schema?.kitID == Self.kitID,
                    "the registry must hold the target kit id, \(Self.kitID) (have \(schema?.kitID ?? ""))")
            #expect(schema?.indices.map(\.name) == ["records_name_idx"],
                    "the registry must hold the target indices (have \(schema?.indices.map(\.name) ?? []))")
            #expect(Self.ladder(schema?.migrations ?? []) == ["0->1", "1->2", "2->3"],
                    "the registry must hold the full ladder (have \(Self.ladder(schema?.migrations ?? [])))")
            let registered = schema?.tables.first { $0.name == "records" }?.columns.map(\.name)
            #expect(registered == ["id", "name", "ref_id", "score", "tag"],
                    "records must register the target layout (have \(registered ?? []))")
            let physical = try await PostgreSQLTestDatabase.strings("""
                SELECT column_name::text FROM information_schema.columns
                WHERE table_schema = '\(PostgreSQLStorage.estateSchemaName)' AND table_name = 'records'
                ORDER BY ordinal_position
                """, in: url)
            #expect(physical == ["id", "name", "ref_id", "score", "tag"],
                    "records must be on disk at the target layout (have \(physical))")
        }
    }
}

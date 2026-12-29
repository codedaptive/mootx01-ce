import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import PersistenceKitSchemaMigrations
import Testing

struct UpgradeDropsPackedRowHlcIndexIntegrationTests: WithIndicesDroppedFixture {
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func upgradeDropsThePackedRowHlcIndexOnPostgres() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        let configuration = EstateConfiguration(
            estateID: UUID(), backend: .postgresql(connectionString: url, poolSize: 1),
            encryptionConfig: .plaintext, cacheConfig: .disabled)
        let indexQuery = """
            SELECT indexname::text FROM pg_indexes
            WHERE schemaname = 'moot' AND tablename = '_storagekit_audit'
            """
        let setup = PostgreSQLStorage(configuration: configuration)
        do {
            try await setup.open(schema: Self.schema)
            _ = try await PostgreSQLTestDatabase.strings(
                #"CREATE INDEX "_storagekit_audit_row_hlc" ON "moot"."_storagekit_audit" ("row_id", "hlc")"#,
                in: url)
            let indexes = try await PostgreSQLTestDatabase.strings(indexQuery, in: url)
            try #require(indexes.contains("_storagekit_audit_row_hlc"))
        } catch {
            await setup.close()
            throw error
        }
        await setup.close()

        let storage = PostgreSQLStorage(configuration: configuration)
        do {
            _ = try await PostgreSQLTestDatabase.strings(
                "DELETE FROM moot._storagekit_meta WHERE key = 'schema_version:persistence-kit-layout'", in: url)
            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            let indexes = try await PostgreSQLTestDatabase.strings(indexQuery, in: url)
            #expect(!indexes.contains("_storagekit_audit_row_hlc"))
            #expect(indexes.contains("_storagekit_audit_row_chrono"))
            #expect(indexes.contains("_storagekit_audit_chrono"))
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }
}

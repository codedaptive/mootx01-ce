import PersistenceKitPostgreSQLTestSupport
import Testing

struct ExistingStoreOpenNoDDLPostgreSQLIntegrationTests: StorageLayoutLedgerFixtures {
    @Test(.freshPostgreSQLDatabase, arguments: [false, true])
    func openAndMigratePreserveCurrentLayout(missingObjects: Bool) async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let initial = makeLayoutStorage(url)
        try await initial.open(schema: Self.kitK)
        await initial.close()
        if missingObjects {
            _ = try await PostgreSQLTestDatabase.strings(#"DROP TABLE "moot"."_storagekit_blobs""#, in: url)
            _ = try await PostgreSQLTestDatabase.strings(#"DROP INDEX "moot"."_storagekit_audit_chrono""#, in: url)
        }
        let before = try await layoutSnapshot(url)
        let reopened = makeLayoutStorage(url)
        try await reopened.open(schema: Self.kitK)
        try await reopened.migrate(to: Self.kitK)
        await reopened.close()
        #expect(try await layoutSnapshot(url) == before)
        if missingObjects {
            #expect(!(try await tableList(url)).contains("moot._storagekit_blobs"))
            let names = try await PostgreSQLTestDatabase.strings("""
                SELECT c.relname FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
                WHERE n.nspname = 'moot' AND c.relname IN ('_storagekit_blobs', '_storagekit_audit_chrono')
                ORDER BY c.relname
                """, in: url)
            #expect(names.isEmpty)
        }
    }
}

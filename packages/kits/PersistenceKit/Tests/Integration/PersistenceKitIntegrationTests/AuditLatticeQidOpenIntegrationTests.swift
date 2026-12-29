import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import SubstrateTypes
import Testing

struct AuditLatticeQidOpenIntegrationTests: WithIndicesDroppedFixture {
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func upgradeAddsTheLatticeQidColumnsToAPreQidPostgresAuditTable() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        _ = try await PostgreSQLTestDatabase.strings("CREATE SCHEMA IF NOT EXISTS \"moot\"", in: url)
        // Historical Rust AUDIT_TABLE and AUDIT_INDEX from commit a4af2b0a94.
        _ = try await PostgreSQLTestDatabase.strings("""
            CREATE TABLE IF NOT EXISTS "moot"."_storagekit_audit" (
              "event_id" TEXT NOT NULL,
              "hlc" BIGINT NOT NULL,
              "physical_time" BIGINT NOT NULL,
              "logical_count" BIGINT NOT NULL,
              "node_id" BIGINT NOT NULL,
              "estate_uuid" TEXT NOT NULL,
              "row_id" TEXT NOT NULL,
              "verb" TEXT NOT NULL,
              "before_adjective" BIGINT,
              "before_operational" BIGINT,
              "before_provenance" BIGINT,
              "after_adjective" BIGINT NOT NULL,
              "after_operational" BIGINT NOT NULL,
              "after_provenance" BIGINT NOT NULL,
              "before_lattice_anchor" BIGINT,
              "after_lattice_anchor" BIGINT NOT NULL,
              "actor" TEXT NOT NULL,
              PRIMARY KEY ("event_id", "hlc")
            )
            """, in: url)
        _ = try await PostgreSQLTestDatabase.strings("""
            CREATE INDEX IF NOT EXISTS "_storagekit_audit_row_hlc"
            ON "moot"."_storagekit_audit" ("row_id", "hlc")
            """, in: url)

        let estateID = UUID()
        let rowID = UUID()
        let storage = PostgreSQLStorage(configuration: EstateConfiguration(
            estateID: estateID, backend: .postgresql(connectionString: url, poolSize: 1),
            encryptionConfig: .plaintext, cacheConfig: .disabled))
        do {
            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            try await storage.open(schema: Self.schema)
            try await storage.auditLog.append(AuditEvent(
                estateUuid: estateID, rowId: rowID,
                hlc: HLC(physicalTime: 1234, logicalCount: 1, nodeID: 2), verb: "update",
                beforeBitmaps: nil, afterBitmaps: (0, 0, 0),
                beforeLatticeAnchor: LatticeAnchor(udcCode: 11, qidPointer: 12345),
                afterLatticeAnchor: LatticeAnchor(udcCode: 22, qidPointer: 67890),
                actor: "test"))
            let events = try await storage.auditLog.eventsForRow(rowID)
            try #require(events.count == 1)
            #expect(events[0].beforeLatticeAnchor?.qidPointer == 12345)
            #expect(events[0].afterLatticeAnchor.qidPointer == 67890)
        } catch {
            await storage.close()
            throw error
        }
        await storage.close()
    }
}

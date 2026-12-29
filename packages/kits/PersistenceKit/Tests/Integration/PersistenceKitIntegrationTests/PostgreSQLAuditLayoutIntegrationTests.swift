@testable import PersistenceKitSchemaMigrations
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import SubstrateTypes
import Testing

@Suite("PostgreSQL audit layout: conversion by the ladder")
struct PostgreSQLAuditLayoutIntegrationTests: AuditLayoutFixtures {

    @Test(.freshPostgreSQLDatabase) func ladderConvertsAPackedLayoutTableKeepingItsRows() async throws {
        guard let url = PostgreSQLTestDatabase.url, let base = PostgreSQLTestDatabase.baseURL else { return }
        let legacy = Self.legacyEvent()
        try await createPackedLayoutTable(url, withReason: true)
        try await insertPackedLayoutRow(url, legacy, withReason: true)

        try await withStorage(url) { storage in
            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            #expect(try await storage.currentSchemaVersion(for: PostgreSQLStorage.auditLayoutKitID) == 1)
            #expect(try await auditColumns(url) == Self.sharedAuditColumns, "the converted table has the shared columns, with TEXT ids")
            #expect(try await PostgreSQLTestDatabase.strings(
                "SELECT indexname::text FROM pg_indexes WHERE schemaname = 'moot' AND tablename = '_storagekit_audit' ORDER BY indexname",
                in: url) == Self.sharedAuditIndexes)

            let fresh = try await freshAuditDefinitions(base: base)
            let converted = try await auditDefinitions(url)
            #expect(converted.columns == fresh.columns, "the converted columns equal a fresh estate's")
            #expect(converted.indexes == fresh.indexes, "the converted indexes equal a fresh estate's")

            try await storage.open(schema: Self.schema)
            #expect(fields(try await storage.auditLog.eventsForRow(legacy.rowId)) == fields([legacy]),
                    "the converted row reads back field for field")

            let later = AuditEvent(
                estateUuid: legacy.estateUuid, rowId: legacy.rowId,
                hlc: HLC(physicalTime: 1_000_000_000_124, logicalCount: 0, nodeID: 1),
                verb: legacy.verb, beforeBitmaps: legacy.beforeBitmaps, afterBitmaps: legacy.afterBitmaps,
                beforeLatticeAnchor: legacy.beforeLatticeAnchor, afterLatticeAnchor: legacy.afterLatticeAnchor,
                actor: "converted-layout-row", reason: nil)
            try await storage.auditLog.append(later)
            #expect(fields(try await storage.auditLog.iterate(after: legacy.hlc, rowID: nil, limit: 10)) == fields([later]))
            #expect(fields(try await storage.auditLog.eventsForRow(legacy.rowId)) == fields([legacy, later]))
        }
    }
}

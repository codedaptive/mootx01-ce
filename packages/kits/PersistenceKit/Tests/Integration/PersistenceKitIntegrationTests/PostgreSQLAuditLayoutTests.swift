@testable import PersistenceKitSchemaMigrations
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Foundation
import PersistenceKit
import SubstrateTypes
import Testing

@Suite("PostgreSQL audit layout: conversion by the ladder")
struct PostgreSQLAuditLayoutTests: AuditLayoutFixtures {

    @Test(.freshPostgreSQLDatabase) func ladderConvertsATableWithoutReason() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        let legacy = Self.legacyEvent(reason: nil)
        try await createPackedLayoutTable(url, withReason: false)
        try await insertPackedLayoutRow(url, legacy, withReason: false)

        try await withStorage(url) { storage in
            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            #expect(try await auditColumns(url).contains("reason:text"), "the hop itself adds reason, before any other open")
            try await storage.open(schema: Self.schema)
            #expect(fields(try await storage.auditLog.eventsForRow(legacy.rowId)) == fields([legacy]))
        }
    }

    @Test(.freshPostgreSQLDatabase) func ladderIsANoOpOnTheCurrentLayout() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await createPackedLayoutTable(url, withReason: true)
        try await withStorage(url) { storage in
            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            try await storage.open(schema: Self.schema)
            let event = Self.crossPortEvent(2)
            try await storage.auditLog.append(event)
            let definitions = try await auditColumnDefinitions(url)

            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            _ = try await upgradeStorageLayout(of: storage, admission: mintSchemaUpgradeAdmission())
            #expect(try await storage.currentSchemaVersion(for: PostgreSQLStorage.auditLayoutKitID) == 1)
            #expect(try await auditColumns(url) == Self.sharedAuditColumns)
            #expect(try await auditColumnDefinitions(url) == definitions, "the ladder leaves the shared layout as it was")
            #expect(fields(try await storage.auditLog.eventsForRow(event.rowId)) == fields([event]))
        }
    }
}

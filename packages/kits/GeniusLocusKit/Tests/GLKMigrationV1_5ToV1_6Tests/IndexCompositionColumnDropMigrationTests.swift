#if GLK_MIGRATION_V1_5_TO_V1_6

import CorpusKit
import Foundation
import GeniusLocusKitTestSupport
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import GeniusLocusKitSchemaMigrations

@testable import GeniusLocusKit

// Tests 1-3 are here; 4-6 are in IndexCompositionColumnDropMigrationTests+UnstampedAndChain.swift, and
// the legacy checkpoint and estate helpers in the Support file.

@Suite("IndexCompositionColumnDropMigration", .serialized)
struct IndexCompositionColumnDropMigrationTests {

    // MARK: §1 Ledger at v3: the column goes, the row stays, current stamped

    @Test
    func v1_5EstateWithLedgerRowDropsTheColumn() async throws {
        let storage = inMemory()
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_5)
        #expect(try await storage.currentSchemaVersion(for: checkpointKitID) == 3)
        #expect(try await checkpointRow(storage)["composition_policy"] == .text("lex=original;dense=original"))

        let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(prep.format == .current)
        // Every historical chain ends in the 1.15 -> 1.16 derivation quality rank capsule,
        // which reports the preparation as migrated.
        #expect(prep.migrated == true)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .current)
        #expect(try await storage.currentSchemaVersion(for: checkpointKitID)
            == CorpusIndexStateStore.schemaDeclaration.version)

        let row = try await checkpointRow(storage)
        #expect(row["composition_policy"] == nil)
        #expect(row["content_id"] == .text("content-1"))
        #expect(row["revision"] == .int(2))
        #expect(row["digest"] == .text("digest-1"))
        #expect(row["index_version"] == .int(7))
        #expect(row["operational_bitmap"] == .bitmap(2))
    }

    // MARK: §2 No ledger row (composite shape): the ladder replays from 0

    @Test
    func v1_5EstateWithoutLedgerRowDropsTheColumn() async throws {
        let storage = inMemory()
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_5, withLedgerRow: false)
        #expect(try await storage.currentSchemaVersion(for: checkpointKitID) == 0)

        let report = try await kit.runIndexCompositionColumnDropMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
        #expect(report == IndexCompositionColumnDropMigrationReport(
            checkpointSchemaVersion: CorpusIndexStateStore.schemaDeclaration.version, format: .v1_6))
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_6)
        let row = try await checkpointRow(storage)
        #expect(row["composition_policy"] == nil)
        #expect(row["content_id"] == .text("content-1"))
        #expect(row["operational_bitmap"] == .bitmap(2))
    }

    // MARK: §3 Idempotence

    @Test
    func prepareTwiceIsNoOpAndDirectRerunLeavesTheLadderAlone() async throws {
        let storage = inMemory()
        let (kit, handle) = try await makeEstate(storage: storage, stampedAt: .v1_5)
        let first = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(first.format == .current)
        let second = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: testNow)
        #expect(second.format == .current)
        #expect(second.migrated == false)

        let report = try await kit.runIndexCompositionColumnDropMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: testNow)
        #expect(report.checkpointSchemaVersion == CorpusIndexStateStore.schemaDeclaration.version)
        #expect(report.format == .v1_6)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_6)
        let row = try await checkpointRow(storage)
        #expect(row["composition_policy"] == nil)
        #expect(row["content_id"] == .text("content-1"))
    }

}

#endif // GLK_MIGRATION_V1_5_TO_V1_6

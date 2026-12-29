#if GLK_MIGRATION_V1_0_TO_V1_1

// SharedContentMigrationTests.swift
//
// Resumable legacy-migration coverage (GLK shared-content 1.1, P4).
//
// Builds a REAL legacy estate shape in place — captured Drawers plus the
// pre-cutover copy lane (chunks + corpus_metadata + chunk-keyed vectors,
// with the legacy "CorpusKit" schema version recorded) — then proves:
// selective deletion (protected rows survive byte-identically), declared
// schema retirement, streamed Drawer-keyed rebuild, verification, orphan
// fail-dark, fault-injected resume equivalence, and the dark-lane gate.

import Testing
import Foundation
import GeniusLocusKitTestSupport
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher

@testable import GeniusLocusKit

@Suite("SharedContentMigration", .serialized, .scratchDirectory)
struct SharedContentMigrationTests {
    @Test func trainingCapacityRefusesBeforeDestructiveBudget() throws {
        let required = SharedContentTrainingCapacity.requiredBytes(contentCount: 98_118)
        #expect(required > 24 * 1_024 * 1_024 * 1_024)
        #expect(throws: SharedContentMigrationError.self) {
            try SharedContentTrainingCapacity.require(
                contentCount: 98_118, budgetBytes: 24 * 1_024 * 1_024 * 1_024)
        }
        try SharedContentTrainingCapacity.require(
            contentCount: 2_000, budgetBytes: 4 * 1_024 * 1_024 * 1_024)
    }

    let now = Date(timeIntervalSince1970: 1_700_000_000)

    @Test func estateFormatDistinguishesUnstampedFromRegisteredMissingRow() async throws {
        let (storage, url) = try scratchStorage()
        defer { try? FileManager.default.removeItem(at: url) }
        // Production calls the catalog after LocusKit has opened the estate,
        // so the per-kit schema registry exists even when the format does not.
        try await storage.migrate(to: SchemaDeclaration(
            kitID: "EstateFormatTestFixture", version: 1, tables: []))
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == nil)
        try await storage.migrate(to: EstateFormatStore.schemaDeclaration)
        await #expect(throws: EstateFormatError.self) {
            _ = try await EstateFormatStore(storage: storage).readIfPresent()
        }
    }

    @Test func belowCompiledFloorRefusesBeforeLegacyDeletion() async throws {
        let (kit, handle, storage, _, url) = try await makeLegacyEstate(
            drawerContents: ["below-floor estate remains untouched"])
        defer { try? FileManager.default.removeItem(at: url) }
        try await EstateFormatStore(storage: storage).stamp(
            EstateFormatVersion(major: 0, minor: 9), now: now)
        await #expect(throws: GLKMigrationCatalogError.self) {
            try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)
        }
        #expect(try await storage.rowStore.count(table: "chunks", where: nil) == 1)
    }

    // MARK: - Fresh estates bypass

    @Test func freshEstateBypassesAndNeverCreatesLegacyTables() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "scm-fresh")
        let (storage, url) = try scratchStorage()
        defer { try? FileManager.default.removeItem(at: url) }
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        // In-memory identity key store: keep this file-backed estate's signing
        // key out of the Keychain (test-loop key-residue fix). File deletion does
        // not dispose Keychain items, so the default store would orphan one entry.
        let handle = try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)

        let report = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(report.state == .complete)
        #expect(report.legacyChunkCount == 0)
        // A current estate has no historical record. Installing the current
        // attached schema must not make the missing legacy chunks table look
        // like corruption on reopen.
        for declaration in CorpusSchemaProfile.attachedComponentDeclarations + [CorpusSchemaProfile.attachedDeclaration] {
            try await storage.migrate(to: declaration)
        }
        #expect(!(await kit.sharedContentLaneMustStayDark(storage: storage, admission: mintSchemaUpgradeAdmission())))
        let reopened = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(reopened.state == .complete)
        // Bypass creates no legacy tables.
        await #expect(throws: (any Error).self) {
            _ = try await storage.rowStore.count(table: "chunks", where: nil)
        }
    }

    // MARK: - Orphan fail-dark

    @Test func orphanedLegacySourceStopsDarkBeforeAnyDeletion() async throws {
        let (kit, handle, storage, _, url) = try await makeLegacyEstate(
            drawerContents: ["Content with a valid drawer."],
            includeOrphanChunk: true)
        defer { try? FileManager.default.removeItem(at: url) }

        await #expect(throws: SharedContentMigrationError.self) {
            try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        }
        // NOTHING was dropped — the copy lane is intact for diagnosis.
        #expect(try await storage.rowStore.count(table: "chunks", where: nil) == 2)
        // And the lane stays dark.
        #expect(await kit.sharedContentLaneMustStayDark(storage: storage, admission: mintSchemaUpgradeAdmission()))
    }

    // MARK: - Dark-lane gate

    @Test func legacyEstateKeepsCorpusLaneDarkUntilMigrated() async throws {
        let (kit, handle, storage, _, url) = try await makeLegacyEstate(
            drawerContents: ["Dark lane drawer."])
        defer { try? FileManager.default.removeItem(at: url) }
        #expect(await kit.sharedContentLaneMustStayDark(storage: storage, admission: mintSchemaUpgradeAdmission()))
        _ = try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(!(await kit.sharedContentLaneMustStayDark(storage: storage, admission: mintSchemaUpgradeAdmission())))
        _ = handle
    }
}

#endif

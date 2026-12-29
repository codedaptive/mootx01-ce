#if GLK_MIGRATION_V1_0_TO_V1_1

import Testing
import Foundation
import PersistenceKitSchemaMigrations
import CorpusKit
import CorpusKitProviders
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SynapseKit
import EngramLib
import SubstrateTypes
@testable import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

// SharedContentMigrationTests: the format stamp moves only for the 1.0 -> 1.1 hop.

extension SharedContentMigrationTests {
    // MARK: - The format stamp moves only for the 1.0 -> 1.1 hop

    /// The fresh branch (no record, no legacy layout) must not lower an estate
    /// whose stored format is already past 1.1.
    @Test func freshBranchNeverLowersAStampPastV1_1() async throws {
        let (kit, handle, storage, url) = try await makeFreshEstate()
        defer { try? FileManager.default.removeItem(at: url) }
        try await EstateFormatStore(storage: storage).stamp(.v1_18, now: now)

        try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)

        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_18)
    }

    /// A complete record whose fingerprint matches the wired ensemble returns
    /// early; that early return must not lower a stamp past 1.1.
    @Test func completeRecordWithMatchingFingerprintNeverLowersAStampPastV1_1() async throws {
        let (kit, handle, storage, url) = try await makeFreshEstate()
        defer { try? FileManager.default.removeItem(at: url) }
        let fingerprint = CorpusContentEngine.configurationFingerprint(
            mode: .attached, models: CorpusEnsemble.defaultEnsemble())
        try await storage.migrate(to: SharedContentMigrationStore.schemaDeclaration)
        try await SharedContentMigrationStore(storage: storage).save(
            SharedContentMigrationRecord(
                state: .complete,
                detectedLayout: "current",
                legacyChunkIDs: [], legacyVectorKeys: [],
                protectedBaseline: [:],
                rebuildCursor: nil, rebuiltContentCount: 0,
                estimatedReclaimableBytes: nil, reclaimedBytes: nil,
                legacyChunkCount: nil, legacyVectorKeyCount: nil,
                ensembleFingerprint: fingerprint,
                providerGenerations: nil),
            now: now)
        try await EstateFormatStore(storage: storage).stamp(.v1_18, now: now)

        try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)

        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_18)
    }

    /// The follow-on ensemble upgrade runs the rebuild to its end on a migrated
    /// estate; the stamp at the end of the rebuild must not lower a stamp past
    /// 1.1. One drawer and a one-provider-to-two-provider upgrade keep it small.
    @Test func ensembleUpgradeNeverLowersAStampPastV1_1() async throws {
        let (kit, handle, storage, _, url) = try await makeLegacyEstate(
            drawerContents: ["Stamp upgrade fixture drawer."])
        defer { try? FileManager.default.removeItem(at: url) }
        let small: [EmbeddingModel] = [.deterministic]
        let first = try await kit.runSharedContentMigration(
            handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: small)
        #expect(first.state == .reclaimPending)
        _ = try await kit.completeSharedContentReclaim(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)
        try await EstateFormatStore(storage: storage).stamp(.v1_18, now: now)

        let big: [EmbeddingModel] = [
            .deterministic,
            .randomIndexing(provider: RandomIndexingProvider())
        ]
        let upgraded = try await kit.runSharedContentMigration(
            handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: big)

        #expect(upgraded.state == .reclaimPending)
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_18)
    }

    /// The hop's own work still moves a 1.0 estate to 1.1, on the rebuild path
    /// and on the fresh path.
    @Test func hopMovesAV1_0StampToV1_1() async throws {
        let (kit, handle, storage, _, url) = try await makeLegacyEstate(
            drawerContents: ["Stamp hop fixture drawer."])
        defer { try? FileManager.default.removeItem(at: url) }
        try await EstateFormatStore(storage: storage).stamp(.v1_0, now: now)
        try await kit.runSharedContentMigration(
            handle: handle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: [.deterministic])
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == .v1_1)

        let (freshKit, freshHandle, freshStorage, freshURL) = try await makeFreshEstate()
        defer { try? FileManager.default.removeItem(at: freshURL) }
        try await EstateFormatStore(storage: freshStorage).stamp(.v1_0, now: now)
        try await freshKit.runSharedContentMigration(handle: freshHandle, admission: mintSchemaUpgradeAdmission(), now: now)
        #expect(try await EstateFormatStore(storage: freshStorage).readIfPresent() == .v1_1)
    }

    /// An unstamped estate stays unstamped on the fresh path and on the rebuild
    /// path: provision and the creation entry (`createCurrentLayout`) stamp the
    /// current format, not this step.
    @Test func unstampedEstatesStayUnstamped() async throws {
        let (kit, handle, storage, url) = try await makeFreshEstate()
        defer { try? FileManager.default.removeItem(at: url) }
        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == nil)

        try await kit.runSharedContentMigration(handle: handle, admission: mintSchemaUpgradeAdmission(), now: now)

        #expect(try await EstateFormatStore(storage: storage).readIfPresent() == nil)

        let (legacyKit, legacyHandle, legacyStorage, _, legacyURL) = try await makeLegacyEstate(
            drawerContents: ["Unstamped legacy fixture drawer."])
        defer { try? FileManager.default.removeItem(at: legacyURL) }
        #expect(try await EstateFormatStore(storage: legacyStorage).readIfPresent() == nil)

        try await legacyKit.runSharedContentMigration(
            handle: legacyHandle, admission: mintSchemaUpgradeAdmission(), now: now, embeddingModels: [.deterministic])

        #expect(try await EstateFormatStore(storage: legacyStorage).readIfPresent() == nil)
    }
}

#endif

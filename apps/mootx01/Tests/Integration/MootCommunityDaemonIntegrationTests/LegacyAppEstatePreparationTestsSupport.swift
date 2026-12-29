// LegacyAppEstatePreparationTestsSupport.swift
//
// Shared helpers for the LegacyAppEstatePreparationTests*.swift files: the per-test
// scratch container, the legacy estate seeder and the host builder.

import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
import Testing
@testable import MootCommunityDaemon

struct MigrationScratch {
    let root: URL
    let support: URL
    let record: EstateRecord

    /// Only registered-default migration cases opt into the capsule's registered gate.
    init(kind: EstateRecordKind = .transient) throws {
        let rootURL = FileManager.default.temporaryDirectory
            .appendingPathComponent("u3-app-estate-\(UUID().uuidString)", isDirectory: true)
        let supportURL = rootURL.appendingPathComponent("Library/Application Support", isDirectory: true)
        root = rootURL
        support = supportURL
        do {
            try FileManager.default.createDirectory(
                at: supportURL,
                withIntermediateDirectories: true,
                attributes: [.posixPermissions: 0o700]
            )
        } catch {
            // A throwing init never returns a value, so the caller's defer cannot
            // run. Delete the root here, on the throw path only.
            try? FileManager.default.removeItem(at: rootURL)
            throw error
        }
        record = EstateRecord(
            name: EstateCatalog.defaultName,
            directory: support
                .appendingPathComponent(EstateCatalog.productIdentifier, isDirectory: true)
                .appendingPathComponent(EstateCatalogNames.databasesFolder, isDirectory: true)
                .appendingPathComponent(EstateCatalog.defaultName, isDirectory: true),
            kind: kind
        )
    }

    var legacyDirectory: URL {
        support.appendingPathComponent("mootx01", isDirectory: true)
    }

    var legacyDatabase: URL {
        legacyDirectory.appendingPathComponent("mootx01.sqlite", isDirectory: false)
    }

    var configurationDirectory: URL {
        record.directory.deletingLastPathComponent().deletingLastPathComponent()
    }

    func remove() {
        try? FileManager.default.removeItem(at: root)
    }
}

func seedLegacyEstate(at databaseURL: URL) async throws -> (estateID: UUID, drawerID: String) {
    try FileManager.default.createDirectory(
        at: databaseURL.deletingLastPathComponent(),
        withIntermediateDirectories: true
    )
    let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: databaseURL))
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: databaseURL)
    ))
    let owner = OwnerCredentials(ownerIdentifier: "u3-migration-seeder")
    let estate = try await Estate.create(storage: storage, owner: owner, now: testNow)
    let drawer = try await estate.capture(CaptureFrame(
        content: "legacy estate sentinel",
        channel: .typed,
        room: "migration",
        latticeAnchor: .udc("004"),
        addedBy: "u3-migration-seeder",
        embeddingModelID: "u3-test-model"
    ), now: Date(timeIntervalSince1970: 1_700_000_000))
    let result = (await estate.estateUUID, drawer.id)
    try await stampSeededEstate(storage: storage, newDatabase: newDatabase, owner: owner)
    await storage.close()
    return result
}

// Registered cases exercise the capsule's registered-default gate; refusal paths stop
// before posture resolution.
// The injected identity store also keeps a federating open's identity in memory.
func makeHost(
    scratch: MigrationScratch,
    readiness: LegacyAppEstateReadiness? = nil
) -> CommunityEstateHost {
    CommunityEstateHost(
        record: scratch.record,
        kit: GeniusLocusKit(),
        ownerIdentifier: "com.mootx01.daemon.u3-test",
        identityKeyStore: InMemoryEstateIdentityKeyStore(),
        legacyApplicationSupportDirectory: scratch.support,
        legacyAppEstateReadiness: readiness
    )
}

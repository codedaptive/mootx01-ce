import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitInMemory
import PersistenceKitSQLite
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
import SQLCipher
@testable import GeniusLocusKit

// GeometryNormalizationTests §6: reserve=0 plaintext, new and encrypted estates need no
// normalization.

extension GeometryNormalizationTests {
    @Test func normalizationRequiresAdmissionEvenForAnEmptyStorage() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        await #expect(throws: SchemaUpgradeNotAdmitted.self) {
            try await GeometryNormalizationCapsule.run(storage: storage, admission: nil)
        }
        await storage.close()
    }

    // MARK: - §6 Pass-through: reserve=0 plaintext estate

    @Test("Pass-through: reserve=0 plaintext estate returns migrated=false")
    func passThroughReserveZeroEstate() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-geo-pt-\(UUID().uuidString).sqlite3")
        defer {
            for suffix in ["", "-wal", "-shm"] {
                try? FileManager.default.removeItem(atPath: url.path + suffix)
            }
        }

        // Create a normal estate through our engine (reserve=0 by construction),
        // stamped current so prepare takes its current-stamp path.
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: geoTestOwner, now: now)
        try await EstateFormatStore(storage: storage).stamp(.current, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage, owner: geoTestOwner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)

        let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)
        #expect(prep.migrated == false, "reserve=0 estate must not trigger normalization")
    }

    // MARK: - §6 A new estate needs no normalization (S-234 R-4)

    @Test("A new estate is created with reserve 0, so normalization does no work on it")
    func newEstateNeedsNoGeometryNormalization() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-geo-new-\(UUID().uuidString).sqlite3")
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: url))
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        _ = try await LocusKit.Estate.create(storage: storage, owner: geoTestOwner, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage, owner: geoTestOwner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = try await GLKMigrationCatalog.createCurrentLayout(
            kit: kit, handle: handle, newDatabase: newDatabase, now: now)

        let report = try await GeometryNormalizationCapsule.run(storage: storage, admission: mintSchemaUpgradeAdmission())
        #expect(report.normalized == false, "normalization does no work on a new estate")
        #expect(report.reserveBytesBefore == 0, "a new estate is created with reserve 0")
        try await kit.close(handle)
        await storage.close()
        #expect(try readReserveBytes(at: url) == 0, "the file header records reserve 0")
    }

    // MARK: - §6 Pass-through: encrypted estate

    @Test("Pass-through: encrypted estate is not geometry-patched")
    func passThroughEncryptedEstate() async throws {
        let url = TestScratch.directory
            .appendingPathComponent("glk-geo-enc-\(UUID().uuidString).sqlite3")
        defer {
            for suffix in ["", "-wal", "-shm"] {
                try? FileManager.default.removeItem(atPath: url.path + suffix)
            }
        }

        // Full-database encrypted estate: SQLCipher header is different from plaintext
        // SQLite (no "SQLite format 3" magic). The geometry capsule must detect this and
        // pass through without patching.
        let keyData = (0..<32).map { _ in UInt8.random(in: 0...255) }
        let keyHex = keyData.map { String(format: "%02x", $0) }.joined()
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0),
            encryptionConfig: .fullDatabase(key: Data(keyData))))
        _ = try await LocusKit.Estate.create(storage: storage, owner: geoTestOwner, now: now)
        // Stamped current so prepare takes its current-stamp path.
        try await EstateFormatStore(storage: storage).stamp(.current, now: now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(
            storage: storage, owner: geoTestOwner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: now)
        _ = keyHex // used for encryption config; suppress warning

        let prep = try await GLKMigrationCatalog.upgrade(kit: kit, handle: handle, admission: mintSchemaUpgradeAdmission(), queue: makeInMemoryQueue(), now: now)
        #expect(prep.migrated == false, "encrypted estate must not be geometry-patched")
    }
}

import Testing
import Synchronization
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSchemaMigrations
import PersistenceKitSQLite
import GeniusLocusKitSchemaMigrations
import SQLCipher
@testable import GeniusLocusKit

extension GeometryNormalizationTests {

    @Test("Sibling creation failure fails normalization")
    func siblingCreationFailureThrows() async throws {
        let dir = TestScratch.directory
            .appendingPathComponent("glk-geo-sib-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let url = dir.appendingPathComponent("estate.sqlite3")

        defer {
            try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: dir.path)
            try? FileManager.default.removeItem(at: dir)
        }

        let (_, _, storage) = try await makeGeometryEstate(at: url, rowCount: 2)

        try FileManager.default.setAttributes([.posixPermissions: 0o555], ofItemAtPath: dir.path)

        await #expect(throws: StorageError.backendError(
            underlying: "geometry normalization: could not create sibling at 0600")) {
            _ = try await GeometryNormalizationCapsule.run(storage: storage, admission: mintSchemaUpgradeAdmission())
        }
    }

    @Test("Sibling is removed when a failure occurs after its creation")
    func siblingRemovedOnFailureAfterCreation() async throws {
        let dir = TestScratch.directory
            .appendingPathComponent("glk-geo-failclean-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let url = dir.appendingPathComponent("estate.sqlite3")
        defer {
            try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: dir.path)
            try? FileManager.default.removeItem(at: dir)
        }

        let (_, _, storage) = try await makeGeometryEstate(at: url, rowCount: 2)

        let siblingURL = url
            .deletingLastPathComponent()
            .appendingPathComponent(
                url.deletingPathExtension().lastPathComponent + ".geo_normalize_tmp.sqlite3")

        let hookFired = Mutex(false)
        _geometryNormalizationTestHookAfterSiblingCreation = { @Sendable s in
            guard s == siblingURL else { return }
            hookFired.withLock { $0 = true }
            try? FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: s.path)
        }
        defer {
            try? FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: siblingURL.path)
            _geometryNormalizationTestHookAfterSiblingCreation = nil
        }

        await #expect {
            _ = try await GeometryNormalizationCapsule.run(storage: storage, admission: mintSchemaUpgradeAdmission())
        } throws: { error in
            guard case let StorageError.backendError(underlying) = error else { return false }
            return underlying.hasPrefix("exec(ATTACH ")
        }

        #expect(hookFired.withLock { $0 })
        #expect(!FileManager.default.fileExists(atPath: siblingURL.path),
                "sibling must be removed by the catch block — cleanup path missing or broken")
    }
}

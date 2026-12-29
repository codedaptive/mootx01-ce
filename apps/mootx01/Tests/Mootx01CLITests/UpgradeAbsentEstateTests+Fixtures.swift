// UpgradeAbsentEstateTests+Fixtures.swift
//
// The in-memory key custody stub and the scratch registered record shared by the
// upgrade absent estate suite's files.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradeAbsentEstateTests {
    /// An in-memory custody stub; it never writes db.key or reaches Keychain. Built with
    /// `fails: true` it throws after recording the call, as a refused key would, so the
    /// fail-closed path of the upgrade is reachable without the real Keychain.
    final class Provider: @unchecked Sendable {
        private let lock = NSLock()
        private var observed: [EstateManifest.Encryption?] = []
        private let fails: Bool
        let key = Data(repeating: 0x2A, count: 32)
        var calls: [EstateManifest.Encryption?] { lock.withLock { observed } }

        init(fails: Bool = false) {
            self.fails = fails
        }

        /// Record the manifest posture at provision, returning fixed estate key bytes, or
        /// throwing when this stub was built to refuse.
        func provide(_ record: EstateRecord) throws -> (key: Data, origin: EstateOpenPosture.KeyOrigin) {
            let posture = try? EstateCatalog.readManifest(of: record).encryption
            lock.withLock { observed.append(posture) }
            guard record.backend == .sqlite else {
                Issue.record("non-file estate key provider must never be called")
                throw CocoaError(.featureUnsupported)
            }
            if fails { throw CocoaError(.fileWriteNoPermission) }
            return (key, .minted)
        }
    }

    /// A scratch catalog plus a named registered record, with no database or keyfile.
    struct Scratch {
        /// The creation stamp every fixture writes into `estate.json`. It is a fixed past
        /// instant, so a refresh that rewrites the manifest with the wall clock shows as a change.
        static let fixtureCreated = "2026-10-26T00:00:00Z"

        let root: URL
        let previous: URL?
        let record: EstateRecord

        /// Register a SQLite or non-file estate and its declared posture. `format` is the
        /// manifest's `formatVersion`: the fixtures that pin a declaration made before format
        /// 1.19 pass `.v1_18` explicitly, and the others take the current format.
        init(posture: EstateManifest.Encryption, backend: EstateBackend = .sqlite,
             format: EstateFormatVersion = .current) throws {
            root = FileManager.default.temporaryDirectory.appendingPathComponent("upgrade-absent-\(UUID().uuidString)")
            previous = EstateCatalog.configurationDirectoryOverride
            let config = root.appendingPathComponent("config")
            try FileManager.default.createDirectory(at: config, withIntermediateDirectories: true)
            EstateCatalog.configurationDirectoryOverride = config
            do {
                var catalog = try EstateCatalog.open()
                let directory = root.appendingPathComponent("estates/absent")
                try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
                try catalog.register(name: "absent", directory: directory, backend: backend)
                record = EstateRecord(name: "absent", directory: directory, backend: backend)
                try EstateCatalog.writeManifest(EstateManifest(name: record.name,
                    schemaVersion: GeniusLocusKitSchema.version, formatVersion: format,
                    encryption: posture, created: Self.fixtureCreated), to: record)
            } catch {
                EstateCatalog.configurationDirectoryOverride = previous
                try? FileManager.default.removeItem(at: root)
                throw error
            }
        }

        /// Restore the estate directory's mode and the catalog override, then remove only this
        /// fixture's files. The mode goes back first, because a read-only directory cannot be emptied.
        func tearDown() {
            // 0o755 is the mode a new directory gets, so write access is back for the removal.
            try? FileManager.default.setAttributes([.posixPermissions: 0o755], ofItemAtPath: record.directory.path)
            EstateCatalog.configurationDirectoryOverride = previous
            try? FileManager.default.removeItem(at: root)
        }
    }
}
#endif

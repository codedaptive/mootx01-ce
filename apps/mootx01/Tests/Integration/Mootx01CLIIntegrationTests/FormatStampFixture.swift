// FormatStampFixture.swift
//
// The format-stamp fixture: its constants, the provisioned estate, and the reads the
// checks make. Raw SQLite edits are in FormatStampFixture+RawSQLite.swift; process-wide
// bindings (environment, standard input, a held port) in FormatStampFixture+Process.swift.

#if os(macOS)
import Foundation
import SQLite3
import Testing
@_spi(Testing) import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import MootEstateOpen
@testable import MootInstallerCore
import Mootx01TestSupport
import PersistenceKit
import PersistenceKitSQLite
@testable import mootx01

/// The estates these tests use, and the raw edits they make to them.
enum FormatStampFixture {

    /// The stamp one minor version below the runtime.
    static var olderVersion: EstateFormatVersion {
        EstateFormatVersion(major: EstateFormatVersion.current.major,
                            minor: EstateFormatVersion.current.minor - 1)
    }

    /// The stamp one minor version above the runtime.
    static var newerVersion: EstateFormatVersion {
        EstateFormatVersion(major: EstateFormatVersion.current.major,
                            minor: EstateFormatVersion.current.minor + 1)
    }

    /// The owner a serve opens an estate with.
    static func owner() -> OwnerCredentials {
        OwnerCredentials(ownerIdentifier: MootPaths.defaultOwnerIdentifier)
    }

    /// The residency a serve resolves to when `MOOTX01_RESIDENCY` is unset.
    static func residency() -> ServeResidency {
        ServeResidency.parse(rawValue: "")
    }

    /// The resident port the mount marker names. `ServeMounts.open` only builds the
    /// marker text from it; nothing binds this port.
    static let port: UInt16 = 4311

    /// The explicit HTTP port of the stale-stamp serve. This process holds it open for
    /// the run (`holdLoopbackPort`), so a serve that bound it before refusing would fail
    /// on the bind and print that instead of the refusal.
    static let staleStampPort: UInt16 = 19131

    /// The explicit HTTP port of the serves with mounts. They run through
    /// `MountSkipServe.run`, whose transport seam returns instead of binding, so nothing
    /// listens on it; an explicit port is never probed before that.
    static let staleMountPort: UInt16 = 19132

    /// A pid no process holds. macOS allocates pids below 100000, so this one is never
    /// live. `ProcessIdentity.isLiveProcess` is asserted false in the test that uses it.
    static let deadPID: Int32 = 999_999

    /// Provision a plaintext estate at `directory` at the current format, then close
    /// it. The sidecars are checked gone, so the snapshots that follow see the file
    /// as it will be on disk.
    static func provisionCurrent(at directory: URL, name: String) async throws -> EstateRecord {
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        let record = EstateRecord(name: name, directory: directory, kind: .transient)
        let newDatabase = try #require(try EstateDatabaseClassifier.sqliteFile(at: record.databaseURL))
        let kit = GeniusLocusKit()
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL)))
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage,
            owner: owner(),
            params: EstateProvisionParams(
                estateName: name, kind: .glk,
                zoomWindowLow: 1, zoomWindowHigh: 10, frameworkProfile: "KnowledgeWork",
                syncMode: .none, lifetime: .ephemeral),
            embeddingModels: [.deterministic],
            now: testNow)
        try await kit.close(handle)
        await storage.close()
        try requireNoSidecars(directory, "after the fixture closed")
        return record
    }

    /// The format the estate's stamp row reads as, through GeniusLocusKit's format store.
    static func formatStamp(of record: EstateRecord) async throws -> EstateFormatVersion? {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: record.databaseURL)))
        do {
            let stamp = try await EstateFormatStore(storage: storage).readIfPresent()
            await storage.close()
            return stamp
        } catch {
            await storage.close()
            throw error
        }
    }

    /// The names in `directory`, as a set. Sidecars and symbolic links are names too.
    static func names(in directory: URL) throws -> Set<String> {
        Set(try FileManager.default.contentsOfDirectory(atPath: directory.path))
    }

    /// Fail the fixture if a SQLite `-wal` or `-shm` sidecar is still in `directory`.
    static func requireNoSidecars(_ directory: URL, _ when: String) throws {
        let left = DrainCommand.walSidecars(in: directory)
        guard left.isEmpty else {
            throw FormatStampFixtureError("sidecars remain \(when): \(left)")
        }
    }
}

#endif

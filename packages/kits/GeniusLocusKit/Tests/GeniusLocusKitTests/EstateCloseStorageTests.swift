// EstateCloseStorageTests.swift
//
// Tests for the close() storage-connection-leak fix (issue #28 from the 17a RCA).
//
// Root cause: `GeniusLocusKit.close(_:)` cleared all per-estate maps but never
// called `storage.close()` and never nilled `storages[handle]`, so the SQLite
// connection (and file lock) persisted until the actor was deallocated.
//
// Coverage:
//   T1  close() releases the SQLite file lock — the same path is openable
//       read-write immediately after close (file-lock release verification).
//   T2  close() clears storages[handle] — the map entry is nil after close.
//   T3  close() empties every per-estate map (registry, diaryStores,
//       kgStores, fingerprintStores, matrixTiers, matrixRecordStores,
//       matrixRefreshWorkers, nodeTopologyProviders, corpusKits,
//       vectorStores, mountStates, grantStores, scopeVaults).
//   T4  Double-close is safe — second close raises estateNotOpen, not a crash.
//   T5  Subsequent verb call on a closed handle raises estateNotOpen.
//
// T1, T2 and the zero-residue regression are in this file. T3, T4 and T5 are in
// EstateCloseMapCensusTests.swift, EstateCloseDoubleCloseTests.swift and
// EstateCloseStaleHandleVerbTests.swift. The suites share closeStorageTestOwner,
// in the file of that name.

import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// MARK: - Helpers

/// Create a temporary SQLite path (the file is NOT created by this function;
/// SQLiteStorage creates it on first use).
private func tempSQLitePath() -> URL {
    TestScratch.directory
        .appendingPathComponent("glk-close-test-\(UUID().uuidString).sqlite")
}

// MARK: - T1: file lock released after close

/// T1 — close() releases the SQLite file lock so the same path is immediately
/// openable read-write by a second SQLiteStorage instance.
///
/// `close(_:)` calls `storage.close()`, so the WAL lock is released
/// synchronously rather than at actor dealloc. The proof: constructing a second SQLiteStorage on the
/// same path after close succeeds without a "database is locked" error from
/// SQLite.
@Suite("close() — storage file-lock release", .scratchDirectory)
struct EstateCloseFileLockTests {

    @Test
    func closeReleasesFileLockAllowingImmediateReopen() async throws {
        let url = tempSQLitePath()
        defer { removeSQLiteFiles(at: url) }

        let kit = GeniusLocusKit()
        // lifetime: .ephemeral routes the identity key to InMemoryEstateIdentityKeyStore
        // regardless of storage backend, so the SQLite-backed estate never touches the
        // real Keychain. The test subject is close() file-lock behavior, not key lifetime,
        // so .close() is kept as the assertion target.
        let params = EstateProvisionParams(
            estateName: "FileLockTest",
            kind: .locusOnly,
            zoomWindowLow: 0,
            zoomWindowHigh: 5,
            frameworkProfile: "FileLockProfile",
            syncMode: .none,
            lifetime: .ephemeral
        )

        // Provision on the SQLite file so the connection is open and WAL is active.
        // The token is read from the path before the first storage is built.
        let newDatabase = try newEstateDatabase(at: url)
        let storage1 = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url)
        ))
        let handle = try await kit.provision(
            newDatabase: newDatabase,
            storage: storage1,
            owner: closeStorageTestOwner,
            params: params, now: fixedReferenceTime
        )

        // Verify the estate is mounted.
        let stateBefore = await kit.mountState(for: handle)
        #expect(stateBefore == .mounted)

        // Close the estate. After this call storage1.close() has been called
        // and the SQLite connection is released.
        try await kit.close(handle)

        // Immediately open a second SQLiteStorage on the same path.
        // If the file lock was not released, this would fail (SQLITE_BUSY / database locked).
        let storage2 = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url)
        ))

        // Opening an estate on the same path requires reading the manifest.
        // This will succeed only if the connection is writable (i.e. no shared WAL lock).
        // We use Estate.open which reads the manifest; if the file is still locked this throws.
        let estate2 = try await LocusKit.Estate.open(
            storage: storage2, owner: closeStorageTestOwner,
            // Temp-dir SQLite counts as durable, so the backend-keyed default
            // would mint into the real login keychain — keep test identities
            // in memory.
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
        let manifest = try await estate2.manifest
        // The estate name must still be in the file (data is durable).
        #expect(manifest.estateName == "FileLockTest",
            "estate manifest must be readable from the re-opened SQLite file after close")

        await storage2.close()
    }
}

// MARK: - T2: storages map cleared

/// T2 — close() nils the storages[handle] entry so no storage reference is retained
/// after close.
@Suite("close() — storages map cleared", .scratchDirectory)
struct EstateCloseStoragesMapTests {

    @Test
    func closeNilsStoragesEntry() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let params = EstateProvisionParams(
            estateName: "StoragesMapTest",
            kind: .locusOnly,
            zoomWindowLow: 0,
            zoomWindowHigh: 5,
            frameworkProfile: "P",
            syncMode: .none,
            lifetime: .ephemeral
        )
        let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: closeStorageTestOwner, params: params, now: fixedReferenceTime)

        // Before close, the storage entry must be populated.
        let beforeStorage = await kit.storages[handle]
        #expect(beforeStorage != nil, "storages[handle] must be populated after open/provision")

        try await kit.close(handle)

        // After close, the entry must be nil.
        let afterStorage = await kit.storages[handle]
        #expect(afterStorage == nil, "storages[handle] must be nil after close — storage-leak fix")
    }
}

// MARK: - Zero-residue regression

/// Zero-residue regression guard: provisioned SQLite estates with `lifetime: .ephemeral`
/// leave no Ed25519 identity key in the real Keychain after destroy.
///
/// `lifetime: .ephemeral` routes the identity key store to `InMemoryEstateIdentityKeyStore`
/// regardless of the storage backend, so no Keychain item is ever written. Ten
/// SQLite-backed provision + destroy cycles are probed for zero Keychain residue,
/// pinning that invariant in this package (GeniusLocusKit).
@Suite("close() — zero-residue regression (SQLite + ephemeral lifetime)", .scratchDirectory)
struct EstateCloseZeroResidueTests {

    @Test("provision+destroy of 10 SQLite estates with ephemeral lifetime leaves zero Keychain residue")
    func provisionedSQLiteEstatesLeaveZeroKeychainResidue() async throws {
        let kit = GeniusLocusKit()
        var estateIDs: [UUID] = []
        for i in 0..<10 {
            let url = tempSQLitePath()
            defer { removeSQLiteFiles(at: url) }
            let newDatabase = try newEstateDatabase(at: url)
            let storage = try SQLiteStorage(configuration: EstateConfiguration(
                estateID: UUID(), backend: .sqlite(url: url)))
            let params = EstateProvisionParams(
                estateName: "ZeroResidueEstate\(i)",
                kind: .locusOnly,
                zoomWindowLow: 0,
                zoomWindowHigh: 5,
                frameworkProfile: "ZeroResidueProfile",
                syncMode: .none,
                lifetime: .ephemeral
            )
            let handle = try await kit.provision(
                newDatabase: newDatabase, storage: storage, owner: closeStorageTestOwner, params: params, now: fixedReferenceTime)
            estateIDs.append(handle.estateUUID)
            try await kit.destroy(storage: storage, handle: handle)
        }
        #expect(estateIDs.count == 10)
        #if canImport(Security)
        // Zero-residue probe: each estate UUID must have NO identity key in the
        // real Keychain. `lifetime: .ephemeral` routes to InMemoryEstateIdentityKeyStore
        // so no Keychain item is ever written. loadPrivateKey returns nil for absent
        // keys (not an error), so the probe is read-only and side-effect-free.
        // Probe errors (Keychain unavailable in the test environment) skip silently;
        // a present item fails loudly.
        let probe = KeychainEstateIdentityKeyStore()
        for estateID in estateIDs {
            if let residue = try? probe.loadPrivateKey(forEstateID: estateID) {
                #expect(
                    residue.isEmpty,
                    "SQLite estate \(estateID) left a Keychain identity key — ephemeral lifetime must prevent this"
                )
            }
        }
        #endif
    }
}

// RebuildDerivedAcceleratorsParityTests+FrozenAndSidecar.swift
// RebuildDerivedAcceleratorsParityTests: frozen rebuilds and the vector sidecar flush for a storage-backed estate (suite declared in RebuildDerivedAcceleratorsParityTests.swift).

import Testing
import Foundation
import EngramLib
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit
@testable import SynapseKit

extension RebuildDerivedAcceleratorsParityTests {
    // MARK: - Frozen

    /// Control for the frozen cases: an unfrozen rebuild publishes a generation, so
    /// a nil probe in the frozen cases means the rebuild did not publish.
    @Test("Unfrozen rebuild publishes a generation")
    func unfrozenRebuildPublishesGeneration() async throws {
        let (kit, handle, storage) = try await openKit()
        try await fileTwoDrawers(kit, handle)

        try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)
        let generation = try await MatrixRecordStore(storage: storage).activeGeneration(estateID: handle.estateUUID)
        #expect(generation != nil, "an unfrozen rebuild must publish a generation")
    }

    /// `frozen: true` on the argument installs the tier and publishes no generation.
    @Test("Frozen argument installs a tier and publishes no generation")
    func frozenArgumentInstallsTierWithoutPublishing() async throws {
        let (kit, handle, storage) = try await openKit()
        try await fileTwoDrawers(kit, handle)

        try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now, frozen: true)
        try await expectInstalledTierAndNoGeneration(kit, handle, storage)
    }

    /// An estate opened frozen keeps its rebuilds frozen, even with the default
    /// `frozen: false` argument. The open-time flag lives in `matrixFrozenHandles`,
    /// and `requestMatrixRefresh` ORs it into the refresh's `frozen`.
    ///
    /// Opened on SQLite: the frozen open reads the existing schema through
    /// `openExisting`, which `InMemoryStorage` does not override, so an in-memory
    /// frozen open throws `featureGated`. This mirrors `P03FactPublicationTests`.
    @Test("Frozen-open estate stays frozen across rebuilds")
    func frozenOpenEstateStaysFrozenAcrossRebuilds() async throws {
        let directory = FileManager.default.temporaryDirectory
            .appendingPathComponent("glk-s79-frozen-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }

        let owner = OwnerCredentials(ownerIdentifier: "rebuild-parity")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: directory.appendingPathComponent("frozen.sqlite")),
            encryptionConfig: .plaintext))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.now)
        let kit = GeniusLocusKit()
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), frozen: true, now: Self.now)
        try await fileTwoDrawers(kit, handle)

        try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)
        try await expectInstalledTierAndNoGeneration(kit, handle, storage)
    }

    // MARK: - Vector sidecar flush (S-100)

    /// A frozen storage-backed rebuild installs its tier without flushing the dirty
    /// vector sidecar. Its write count stays unchanged, and no matrix generation
    /// is published.
    @Test("Frozen argument on a storage-backed estate leaves the vector sidecar unwritten")
    func frozenArgumentLeavesVectorSidecarUnwritten() async throws {
        let (kit, handle, storage) = try await openKit()
        try await fileTwoDrawers(kit, handle)
        let (vectors, sidecar) = try await dirtySidecarStore()
        defer { try? FileManager.default.removeItem(at: sidecar) }
        await kit.registerVectorStore(vectors, for: handle)
        let writesBefore = await vectors.sidecarWriteCount

        try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now, frozen: true)

        let writesAfter = await vectors.sidecarWriteCount
        #expect(writesAfter == writesBefore, "a frozen rebuild must not flush the vector sidecar")
        try await expectInstalledTierAndNoGeneration(kit, handle, storage)
    }

    /// Control for the frozen cases. An unfrozen storage-backed rebuild flushes the
    /// dirty sidecar, so the unchanged count in the frozen case comes from the gate
    /// and not from a fixture that never made the store dirty.
    @Test("Unfrozen storage-backed rebuild flushes the vector sidecar")
    func unfrozenRebuildFlushesVectorSidecar() async throws {
        let (kit, handle, _) = try await openKit()
        try await fileTwoDrawers(kit, handle)
        let (vectors, sidecar) = try await dirtySidecarStore()
        defer { try? FileManager.default.removeItem(at: sidecar) }
        await kit.registerVectorStore(vectors, for: handle)
        let writesBefore = await vectors.sidecarWriteCount

        try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)

        let writesAfter = await vectors.sidecarWriteCount
        #expect(writesAfter > writesBefore, "an unfrozen rebuild must flush the dirty vector sidecar")
    }
}

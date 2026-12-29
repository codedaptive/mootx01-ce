// RebuildDerivedAcceleratorsParityTests+BareEstate.swift
// RebuildDerivedAcceleratorsParityTests: a bare estate with no retained storage, its tier and its sidecar (suite declared in RebuildDerivedAcceleratorsParityTests.swift).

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
    // MARK: - Bare estate

    /// A mounted estate whose storage is not retained still gets a matrix tier.
    ///
    /// The two drawers make the audit log non-empty. A tier that reflects them has
    /// `liveRowCount == 2`, so an empty tier cannot pass the check.
    @Test("Bare estate installs a matrix tier decayed as of now, deterministically")
    func bareEstateInstallsDeterministicTier() async throws {
        let (kit, handle, _) = try await openKit()
        try await fileTwoDrawers(kit, handle)
        await kit.dropRetainedStorage(handle)

        try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)
        let tierAfterFirstRebuild = await kit.matrixTiers[handle]
        let firstTier = try #require(tierAfterFirstRebuild, "rebuild must install a matrix tier for a bare estate")
        #expect(firstTier.decayedAsOfMs == Self.nowMillis, "decay clock must be the epoch-ms of now")
        #expect(firstTier.liveRowCount == 2, "tier must reflect the two filed drawers")

        try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)
        let tierAfterSecondRebuild = await kit.matrixTiers[handle]
        #expect(tierAfterSecondRebuild == firstTier, "two rebuilds at the same now must install equal tiers")
    }

    /// A bare frozen rebuild installs its tier in memory and leaves the sidecar
    /// unwritten. The bare branch follows the same flush rule as the storage-backed
    /// branch.
    @Test("Bare frozen rebuild installs a tier and leaves the vector sidecar unwritten")
    func bareFrozenRebuildLeavesVectorSidecarUnwritten() async throws {
        let (kit, handle, storage) = try await openKit()
        try await fileTwoDrawers(kit, handle)
        let (vectors, sidecar) = try await dirtySidecarStore()
        defer { try? FileManager.default.removeItem(at: sidecar) }
        await kit.registerVectorStore(vectors, for: handle)
        await kit.dropRetainedStorage(handle)
        let writesBefore = await vectors.sidecarWriteCount

        try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now, frozen: true)

        let writesAfter = await vectors.sidecarWriteCount
        #expect(writesAfter == writesBefore, "a frozen bare rebuild must not flush the vector sidecar")
        try await expectInstalledTierAndNoGeneration(kit, handle, storage)
    }

    /// An unfrozen bare rebuild flushes the dirty sidecar, as the storage-backed one
    /// does.
    @Test("Bare unfrozen rebuild flushes the vector sidecar")
    func bareUnfrozenRebuildFlushesVectorSidecar() async throws {
        let (kit, handle, _) = try await openKit()
        try await fileTwoDrawers(kit, handle)
        let (vectors, sidecar) = try await dirtySidecarStore()
        defer { try? FileManager.default.removeItem(at: sidecar) }
        await kit.registerVectorStore(vectors, for: handle)
        await kit.dropRetainedStorage(handle)
        let writesBefore = await vectors.sidecarWriteCount

        try await kit.rebuildDerivedAccelerators(for: handle, now: Self.now)

        let writesAfter = await vectors.sidecarWriteCount
        #expect(writesAfter > writesBefore, "an unfrozen bare rebuild must flush the dirty vector sidecar")
    }
}

// MARK: - Test seams

/// States the public surface cannot reach directly. Each helper writes one
/// actor-isolated property and nothing else.
fileprivate extension GeniusLocusKit {
    /// Drops the estate's retained storage while the estate stays registered. The
    /// handle is then mounted with no storage, so no matrix worker can be built for it.
    func dropRetainedStorage(_ handle: EstateHandle) {
        storages[handle] = nil
    }
}

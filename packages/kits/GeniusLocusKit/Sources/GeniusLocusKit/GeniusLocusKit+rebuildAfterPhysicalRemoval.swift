// GeniusLocusKit+rebuildAfterPhysicalRemoval.swift
//
// Narrow SPI for destructive, offline developer maintenance. This surface is
// intentionally not part of the ordinary GeniusLocusKit API: callers must opt
// in with `@_spi(EstateMaintenance) import GeniusLocusKit` and must operate on
// a quiesced copy of an estate.

import Foundation
@_spi(EstateMaintenance) import CorpusKit
import LocusKit
import PersistenceKit
import SubstrateTypes

extension GeniusLocusKit {
    /// Force authoritative rebuilds after a staged physical removal.
    ///
    /// The estate's matrix records are invalidated first (the matrix refresh
    /// worker is closed, then `MatrixRecordStore.invalidate`), so retained or
    /// scrubbed audit history is folded from zero. Corpus maintenance reconstructs BM25 and
    /// maintained counts, retrains the basis, and replaces surviving vectors.
    /// LocusKit open rebuilds container fingerprints; affected Bundle A rows
    /// are reconstructed from surviving drawers, while unreconstructable
    /// Bundle B history remains cleared. The final full-tree rollup replaces
    /// all surviving Merkle roots.
    @_spi(EstateMaintenance)
    public func rebuildAfterPhysicalRemoval(
        for handle: EstateHandle,
        affectedWingIDs: [String],
        now: Date
    ) async throws -> PhysicalRemovalRebuildSummary {
        bumpRecallGeneration(handle)
        defer { bumpRecallGeneration(handle) }
        let storage = try openStorage(handle)
        let frozen = matrixFrozenHandles.contains(handle)
        if let worker = matrixRefreshWorkers[handle] {
            await worker.close()
            matrixRefreshWorkers[handle] = nil
        }
        let snapshotStore = MatrixRecordStore(storage: storage)
        try await snapshotStore.attach()
        try await snapshotStore.invalidate(estateID: handle.estateUUID)
        let drawerStore = try await DrawerStore(storage: storage, frozen: frozen, now: now)
        await drawerStore.installFactDerivationAcceptanceSource(GLKFactDerivationAcceptanceSource(storage: storage))

        // corpusKits holds CorpusContentEngine. Its SPI method rebuilds BM25,
        // counts, and vectors from the surviving active content set.
        let corpusSummary: CorpusPhysicalRemovalRebuildSummary?
        if let corpus = corpusKits[handle] {
            corpusSummary = try await corpus.rebuildAfterPhysicalRemoval(now: now)
        } else {
            corpusSummary = nil
        }

        let estate = try estate(for: handle)
        let bundleSummary = try await rebuildAffectedNodeBundles(
            storage: storage,
            frozen: frozen,
            estate: estate,
            affectedWingIDs: affectedWingIDs,
            now: now)
        try await rebuildDerivedAccelerators(for: handle, now: now)

        try await estate.rollupAllMerkleRoots(now: now)
        let liveDrawers = try await drawerStore.allDrawers().filter { $0.tombstonedAt == nil }
        let replayedLiveRows = MatrixTier.rebuild(
            from: try await auditLog(for: handle)).liveRowCount
        guard let matrixTier = matrixTiers[handle],
              let persisted = try await snapshotStore.load(estateID: handle.estateUUID),
              persisted == matrixTier,
              matrixTier.liveRowCount == replayedLiveRows else {
            throw GeniusLocusKitError.underlyingEstateFailure(
                reason: "estate maintenance: rebuilt Matrix did not match audit replay")
        }
        return PhysicalRemovalRebuildSummary(
            liveDrawerCount: liveDrawers.count,
            matrixLiveRowCount: Int(matrixTier.liveRowCount),
            activeChunkCount: corpusSummary?.activeChunkCount ?? 0,
            rebuiltBundleRooms: bundleSummary.rebuiltRooms,
            rebuiltBundleWings: bundleSummary.rebuiltWings
        )
    }

    private func rebuildAffectedNodeBundles(
        storage: any Storage,
        frozen: Bool,
        estate: LocusKit.Estate,
        affectedWingIDs: [String],
        now: Date
    ) async throws -> (rebuiltRooms: Int, rebuiltWings: Int) {
        let drawerStore = try await DrawerStore(storage: storage, frozen: frozen, now: now)
        await drawerStore.installFactDerivationAcceptanceSource(GLKFactDerivationAcceptanceSource(storage: storage))
        let bundleStore = try await NodeBundleStore(storage: storage)
        let estateID = await estate.estateUUID
        let materializer = BundleMaterializer(
            drawers: drawerStore,
            bundles: bundleStore,
            families: EstateFingerprintFamilies(
                estateUUID: estateID.uuidString))

        var rebuiltRooms = 0
        var rebuiltWings = 0
        for wingID in Array(Set(affectedWingIDs)).sorted() {
            guard let id = UUID(uuidString: wingID),
                  let wing = try await estate.nodeStore.getNode(id: id),
                  wing.depth == 1,
                  wing.lifecycle == 0 else { continue }
            let rooms = try await estate.nodeStore.childNodes(parentId: id)
                .filter { $0.depth == 2 && $0.lifecycle == 0 }
                .sorted { $0.lookupName < $1.lookupName }
            for room in rooms {
                try await materializer.materializeRoom(
                    wing: wing.displayName, room: room.displayName, now: now)
                rebuiltRooms += 1
            }
            try await materializer.rollUpWing(wing: wing.displayName, now: now)
            rebuiltWings += 1
        }
        return (rebuiltRooms, rebuiltWings)
    }
}

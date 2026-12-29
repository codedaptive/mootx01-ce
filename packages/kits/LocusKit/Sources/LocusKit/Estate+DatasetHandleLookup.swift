import Foundation
import SubstrateTypes
import SubstrateKernel
import SubstrateLib

public extension Estate {

    // MARK: findDatasetHandles

    /// All drawers with `contentKind == .dataset` that reference `datasetId`,
    /// in the `allDrawers()` order: `eventTime`, `content`, then `id`,
    /// ascending.
    ///
    /// Performs a full-corpus scan because dataset handles are rare
    /// (O(datasets), not O(drawers)).
    func findDatasetHandles(datasetId: UUID) async throws -> [Drawer] {
        let all = try await store.allDrawers()
        return all.compactMap { drawer -> Drawer? in
            guard drawer.contentKind == .dataset else { return nil }
            guard let content = try? DatasetHandleContent.decode(from: drawer.content) else {
                return nil
            }
            return content.datasetId == datasetId ? drawer : nil
        }
    }

    // MARK: resolveActiveDatasetHandle

    /// Return the active dataset handle for `datasetId`, or throw.
    ///
    /// - If no handle exists for the id: throws
    ///   `LocusKitError.drawerNotFound(id:)`.
    /// - If a handle exists but is withdrawn (state in cluster B):
    ///   throws `LocusKitError.withdrawnDatasetHandle(datasetId:)`.
    /// - If a handle exists and is active (state in cluster A): returns
    ///   the handle drawer.
    ///
    /// Withdrawal is a belief-state change, NOT a destructive erase.
    /// The backing dataset table is NOT dropped by this call. Use GLK's
    /// `GeniusLocusKit.expunge` to erase both the handle and the table.
    func resolveActiveDatasetHandle(datasetId: UUID) async throws -> Drawer {
        let handles = try await findDatasetHandles(datasetId: datasetId)
        guard !handles.isEmpty else {
            throw LocusKitError.drawerNotFound(id: datasetId.uuidString)
        }
        // Search for a cluster-A (currently believed) non-tombstoned handle.
        if let active = handles.first(where: { drawer in
            guard drawer.tombstonedAt == nil else { return false }
            // Bits 0–5 of adjectiveBitmap encode the State raw value (cookbook §2.3).
            // An undeclared raw decodes to .rejected (cluster C), which is not
            // cluster A, so it is never picked as the live handle.
            let stateRaw = Int(BitField.extractField(drawer.adjectiveBitmap, shift: 0, width: 6))
            let state = State(rawValue: stateRaw) ?? .rejected
            return state.isClusterA
        }) {
            return active
        }
        // All handles are withdrawn, superseded, expired, or tombstoned.
        throw LocusKitError.withdrawnDatasetHandle(datasetId: datasetId)
    }
}

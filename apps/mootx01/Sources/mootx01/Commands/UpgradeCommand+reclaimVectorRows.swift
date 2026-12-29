// UpgradeCommand+reclaimVectorRows.swift
//
// The vector-row reclaim the vector reclaim step runs on an open storage.

import Foundation
import PersistenceKit
import SynapseKit

extension UpgradeCommand {
    /// Deletes the vector rows of the retired model families and of every
    /// non-serving model from `storage`, then returns the file's free pages to
    /// the filesystem when any row was deleted.
    ///
    /// The deletes run on the storage's shared `VectorStore`
    /// (`VectorStore.shared(for:)`), looked up as the first action, so a store
    /// already held on `storage` is the one that reclaims. A held store opened
    /// with a different sidecar makes this throw
    /// `SynapseKitError.storeConfigurationMismatch` before anything is deleted;
    /// the reclaim never builds a second store over the same connection.
    ///
    /// `storage` must already have `VectorStore.schemaDeclaration` open: the
    /// deletes go by the declared primary key of `vectors`. The parameter also
    /// requires `StorageMaintenance`, because the page reclaim
    /// (`performMaintenance`) is declared there and not on `Storage`. Every
    /// caller passes a `SQLiteStorage`, which conforms to both.
    ///
    /// - Parameters:
    ///   - storage: An open storage connection with the vector schema declared.
    ///   - retiredModelIDs: Model ids whose rows are deleted wherever they sit.
    /// - Returns: The rows deleted per class, and the bytes the page reclaim
    ///   returned (zero when no row was deleted, so no reclaim ran).
    /// - Throws: `SynapseKitError.storeConfigurationMismatch` when the storage's
    ///   live store was opened with another sidecar; any storage error from the
    ///   deletes or from the page reclaim.
    static func reclaimVectorRows(
        storage: any Storage & StorageMaintenance & AnyObject,
        retiredModelIDs: [String]
    ) async throws -> (retiredModelRows: Int, nonServingRows: Int, reclaimedBytes: Int64) {
        let vectors = try VectorStore.shared(for: storage)
        let counts = try await vectors.reclaimRetiredVectorRows(retiredModelIDs: retiredModelIDs)
        var reclaimedBytes: Int64 = 0
        if counts.retiredModelRows + counts.nonServingRows > 0 {
            reclaimedBytes = try await storage.performMaintenance().reclaimedBytes
        }
        return (retiredModelRows: counts.retiredModelRows,
                nonServingRows: counts.nonServingRows,
                reclaimedBytes: reclaimedBytes)
    }
}

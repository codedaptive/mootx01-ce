// CorpusContentEngine+ReleaseRetainedSharedRows.swift
// Releasing the derived rows retained for shared representation families.
import PersistenceKit
import SynapseKit

extension CorpusContentEngine {
    /// Delete decodable stored positions only in families whose foreign claims
    /// have ended. Keep bit 16 while any family is shared so the next sweep can
    /// finish cleanup, even if this sweep has no rows to delete.
    /// Undecodable vectors rows of the retained ids are deleted whatever their
    /// family, in the same serializable transaction as the positions read; the
    /// count is logged when above zero.
    func releaseRetainedSharedRows() async throws {
        let ids = try await indexState.sharedRowsRetainedContentIDs()
        guard !ids.isEmpty else { return }
        let shared = try await sharedRepresentationFamilies()
        var keys: [String] = []
        for id in ids {
            keys.append(contentsOf: try await unitKeys(for: id).sorted())
        }
        // A constant copy: the @Sendable transaction closure cannot capture the `var`.
        let removedKeys = keys
        let vectorStore = vectorStore
        let undecodable: Int
        let held: Set<VectorExactKey>
        do {
            (undecodable, held) = try await storage.transaction(isolation: .serializable) { txn in
                let deleted = try await vectorStore.deleteUndecodableVectors(itemIDs: removedKeys, in: txn.rowStore)
                return (deleted, try await vectorStore.vectorPositions(itemIDs: removedKeys, in: txn.rowStore))
            }
        } catch let error as SynapseKitError {
            throw StorageError.backendUnavailable(reason: "\(error)")
        }
        if undecodable > 0 {
            contentEngineLog.info("retained shared rows: deleted \(undecodable, privacy: .public) undecodable vector rows")
        }
        let owed = derivedVectorKeys(unitKeys: removedKeys, shared: shared).filter(held.contains)
        if !owed.isEmpty { try await vectorStore.deleteVectors(keys: owed) }
        if shared.isEmpty {
            try await indexState.clearSharedRowsRetained(contentIDs: ids)
        }
    }
}

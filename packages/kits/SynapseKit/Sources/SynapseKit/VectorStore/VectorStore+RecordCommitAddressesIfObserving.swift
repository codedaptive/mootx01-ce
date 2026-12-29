// VectorStore+RecordCommitAddressesIfObserving.swift
// Records the address of every stored row for a subscribed store.

import PersistenceKit

extension VectorStore {

    /// Record the position and generation of every `vectors` row, once per
    /// store, when the store is subscribed; otherwise do nothing.
    ///
    /// A SQLite delete notification carries only the row id and the row is
    /// gone when it arrives, so the address must be known before the delete
    /// commits. A store path that deletes `vectors` rows without a delete
    /// credit calls this before its first delete or transaction.
    ///
    /// The subscription precedes the read, so a row committed while the read
    /// is suspended may already have an address from its notification. That
    /// address is at least as new as the one read and is kept.
    func _recordCommitAddressesIfObserving() async throws {
        guard commitObservation != nil, !commitAddressesRecorded else { return }
        do {
            let rows = try await storage.rowStore.query(
                table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil,
                columns: ["id", "item_id", "vector_index", "model_id", "generation"])
            for row in rows {
                guard case let .uuid(key)? = row["id"], commitPositions[key] == nil else { continue }
                _rememberCommitPosition(key, values: row.values)
            }
            commitAddressesRecorded = true
        } catch {
            throw (error as? SynapseKitError)
                ?? .storeUnavailable("commit address inventory failed: \(error)")
        }
    }
}

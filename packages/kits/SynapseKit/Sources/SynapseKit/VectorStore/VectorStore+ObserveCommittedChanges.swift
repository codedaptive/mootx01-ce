// VectorStore+ObserveCommittedChanges.swift
// Subscribing to the vectors table's commit notifications.

import PersistenceKit

extension VectorStore {

    /// Subscribe to committed inserts, updates and deletes of `vectors`, once
    /// per store. Reads no rows, so addresses of rows committed before the
    /// subscription stay unknown until `_recordCommitAddressesIfObserving`
    /// inventories them.
    func _observeCommittedChanges() {
        guard commitObservation == nil else { return }
        let changes = storage.observer.observe(table: "vectors", events: [.insert, .update, .delete])
        commitObservation = Task { [weak self] in
            for await change in changes {
                guard !Task.isCancelled else { break }
                await self?._queueCommittedChange(change)
            }
        }
    }
}

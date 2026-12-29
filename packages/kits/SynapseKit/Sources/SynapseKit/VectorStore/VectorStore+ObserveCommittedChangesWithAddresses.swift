// VectorStore+ObserveCommittedChangesWithAddresses.swift
// The address inventory that lets a delete notification name its row.

import PersistenceKit

extension VectorStore {

    /// Subscribe to commit notifications and inventory the address of every
    /// row already in the table. Float lane builds and loads, shadow
    /// transitions and recovery call this before they read, so a later delete
    /// is scoped to its model instead of dropping every float lane.
    func _observeCommittedChangesWithAddresses() async throws {
        _observeCommittedChanges()
        try await _recordCommitAddressesIfObserving()
    }
}

// SQLiteBackend+Notifications.swift
//
// The backend's buffered row and blob change notifications.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

extension SQLiteBackend {
    /// One buffered change notification: a row change for `observe(table:)`
    /// subscribers, the keys of an unobserved update, or a blob change for
    /// `observeBlobs()` subscribers.
    enum PendingNotification: Sendable {
        case row(TableChange)
        case updatedKeys(table: String, keys: [RowKey])
        case blob(BlobChange)
    }

    /// Report a row change: buffered while a transaction is open, delivered
    /// now otherwise.
    func notifyObservers(_ change: TableChange) {
        record(.row(change))
    }

    /// Report the keys an unobserved update wrote: buffered while a
    /// transaction is open, delivered now otherwise. Delivery builds a
    /// key-only update change per key only for the receivers it finds then.
    func notifyUpdatedKeys(table: String, keys: [RowKey]) {
        record(.updatedKeys(table: table, keys: keys))
    }

    /// Report a blob change to the subscribers registered via observeBlobs():
    /// buffered while a transaction is open, delivered now otherwise. The
    /// incremental replication session accumulates dirty blob keys from these
    /// without polling.
    func notifyBlobChange(_ change: BlobChange) {
        record(.blob(change))
    }

    private func record(_ notification: PendingNotification) {
        if inTransaction {
            pendingNotifications.append(notification)
        } else {
            deliver([notification])
        }
    }

    /// Yield `notifications` inline on this actor, in write order, without
    /// waiting for subscribers to consume them. Delivery completes before the
    /// write returns, so a later subscriber cannot receive an earlier write.
    private func deliver(_ notifications: [PendingNotification]) {
        guard let registry = observerRegistry, !notifications.isEmpty else { return }
        for notification in notifications {
            switch notification {
            case .row(let change): registry.notify(change)
            case .updatedKeys(let table, let keys): deliverUpdatedKeys(table: table, keys: keys, registry: registry)
            case .blob(let change): registry.notifyBlob(change)
            }
        }
    }

    /// Yield one key-only update change per key, in the order of `keys`, to each
    /// receiver registered now. With no receiver, no change is built.
    private func deliverUpdatedKeys(table: String, keys: [RowKey], registry: SQLiteObserverRegistry) {
        let receivers = registry.updateReceivers(table: table)
        guard !receivers.isEmpty else { return }
        for key in keys {
            let change = TableChange(table: table, event: .update, rowKey: key)
            for receiver in receivers { receiver.yield(change) }
        }
    }

    /// Deliver the notifications buffered by the transaction that just
    /// committed.
    func deliverCommitted() {
        let committed = pendingNotifications
        pendingNotifications.removeAll()
        deliver(committed)
    }
}

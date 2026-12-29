// SQLiteObserver.swift
//
// SQLite change notification. SQLiteBackend reports every row change
// (insertRow, upsertRow, updateRows, deleteRows) and every blob change
// (putBlob, deleteBlob) from the write call site, where the column values and
// blob bytes are at hand (an update nobody observes reports only its keys, and
// delivery builds key-only changes); no sqlite3_update_hook is installed. Inside a
// transaction the changes are buffered and delivered, in write order, after
// the COMMIT succeeds; a rollback discards them (PERSISTENCEKIT_SPEC B-2a).
// SQLiteBackend.deliver yields inline on the backend actor, so subscribers
// see changes in write order and never receive writes completed before subscribing.
//
// The registry (SQLiteObserverRegistry.swift) keeps row subscribers (per table) and blob subscribers
// (global, every BlobChange). observeBlobs() registers into the blob list.
// Each subscriber list is pruned when its continuation terminates.

import Foundation
import PersistenceKit

final class SQLiteObserver: StorageObserver, Sendable {
    let registry: SQLiteObserverRegistry

    init(registry: SQLiteObserverRegistry) {
        self.registry = registry
    }

    func observe(table: String, events: Set<StorageEvent>) -> AsyncStream<TableChange> {
        registry.register(table: table, events: events)
    }

    /// Subscribe to blob put/delete events on the SQLite blob store.
    ///
    /// MECHANISM: SQLiteBackend reports each put/delete with its key and bytes
    /// from the write call site; outside a transaction it is delivered at once,
    /// inside one it is delivered after the COMMIT succeeds and dropped on
    /// rollback (PERSISTENCEKIT_SPEC B-2a). observeBlobs() connects the caller
    /// into the registry's blob-subscriber list so those notifications arrive as
    /// an async stream.
    ///
    /// INCREMENTAL REPLICATION: IncrementalReplicationSession subscribes via this
    /// method and accumulates events in its BlobDirtySet. The dirty-set is
    /// in-memory, so it is lost on process restart; the caller falls back to a
    /// full-snapshot on restart (same semantics as the row dirty-set). The
    /// subscription is live before this method returns: it receives every change
    /// committed after that return, and none from writes completed before
    /// subscribing. A full snapshot establishes the earlier state; this stream
    /// tracks subsequent deltas.
    func observeBlobs() -> AsyncStream<BlobChange> {
        registry.registerBlobs()
    }
}

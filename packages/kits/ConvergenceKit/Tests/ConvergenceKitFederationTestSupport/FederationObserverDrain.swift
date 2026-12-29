import Foundation
import ConvergenceKit
import ConvergenceKitFederation
import PersistenceKit

/// Test-only ordering of an enabled Federation engine's observer workers.
public enum FederationObserverDrain {
    /// Waits until every change made by a write call (row-store write or transaction)
    /// that returned before this call, on every push-eligible manifest table, has
    /// been handled by its observer worker and its outbox append transaction has
    /// finished. In-flight write calls are not covered. No marker entry remains
    /// in the outbox on return; marker rows and their sync metadata stay in storage.
    ///
    /// The engine must be enabled on this same storage instance. Supply a fresh,
    /// exclusively used UUID marker for every table whose direction is not pullOnly.
    /// Each marker must ship through its table's outbound path: authorisation,
    /// projection or an outbound fence withholding it causes a timeout.
    /// Missing tables, invalid UUID keys and already-queued keys are refused, in
    /// that order, before any write. Storage errors propagate unchanged.
    public static func wait(
        storage: any Storage,
        manifest: SyncManifest,
        markers: [FederationDrainMarker],
        timeout: Duration = .seconds(30)
    ) async throws {
        for table in manifest.tables where table.direction != .pullOnly {
            guard markers.contains(where: { $0.table == table.name }) else {
                throw FederationObserverDrainError.missingMarker(table: table.name)
            }
        }
        let keys = try markers.map { marker -> UUID in
            switch marker.row[marker.primaryKeyColumn] {
            case .uuid(let key): return key
            case .text(let text):
                if let key = UUID(uuidString: text) { return key }
            default: break
            }
            throw FederationObserverDrainError.markerKeyNotUUID(table: marker.table)
        }
        let queued = try await FedOutboxStore.readBatch(
            from: storage, table: FederationSyncEngine.outboxTable)
        for (marker, key) in zip(markers, keys) {
            if queued.contains(where: { $0.tableName == marker.table && UUID(uuidString: $0.rowKey) == key }) {
                throw FederationObserverDrainError.markerAlreadyQueued(table: marker.table)
            }
        }
        for marker in markers {
            _ = try await storage.rowStore.upsert(
                table: marker.table, values: marker.row, conflictColumns: [marker.primaryKeyColumn])
        }
        // This deadline bounds failure only; success returns on the first complete batch.
        let deadline = ContinuousClock.now.advanced(by: timeout)
        while true {
            let batch = try await FedOutboxStore.readBatch(
                from: storage, table: FederationSyncEngine.outboxTable)
            let missing = zip(markers, keys).first { marker, key in
                !batch.contains { $0.tableName == marker.table && UUID(uuidString: $0.rowKey) == key }
            }
            guard let missing else { break }
            guard ContinuousClock.now < deadline else {
                throw FederationObserverDrainError.timedOut(table: missing.0.table)
            }
            await Task.yield()
            try await Task.sleep(for: .milliseconds(10))
        }
        try await storage.transaction(isolation: .serializable) { transaction in
            for (marker, key) in zip(markers, keys) {
                try await FedOutboxStore.deleteEntries(
                    tableName: marker.table, rowKeys: [key], in: transaction,
                    table: FederationSyncEngine.outboxTable)
            }
        }
    }
}

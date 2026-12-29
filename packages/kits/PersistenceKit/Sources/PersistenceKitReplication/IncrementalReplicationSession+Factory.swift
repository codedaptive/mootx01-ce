// IncrementalReplicationSession+Factory.swift
//
// Session factory and the test-support consumption signal.

import Foundation
import MootProductIdentity
import PersistenceKit
import SubstrateTypes
import OSLog

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKitReplication")

extension IncrementalReplicationSession {

    // MARK: - Factory

    /// Start an incremental replication session on `source`.
    ///
    /// Subscribes to all schema-declared tables for insert, update, and delete
    /// events, and to the blob store for put and delete events. Row changes are
    /// accumulated in `DirtySet`; blob changes in `BlobDirtySet`.
    ///
    /// - Parameters:
    ///   - source: The source storage to observe.
    ///   - schema: The schema governing which tables to watch.
    /// - Returns: A live session. Keep it alive for the duration of the
    ///   replication period; discard to cancel subscriptions.
    public static func start(
        source: any Storage,
        schema: SchemaDeclaration
    ) -> IncrementalReplicationSession {
        let dirty = DirtySet(schema: schema)
        let blobDirty = BlobDirtySet()
        let consumption = Consumption()
        var tasks: [Task<Void, Never>] = []

        // Subscribe to every schema-declared table.
        for table in schema.tables {
            let stream = source.observer.observe(
                table: table.name,
                events: [.insert, .update, .delete]
            )
            // One async task per table. Tasks are cancelled on session deinit.
            let task = Task {
                for await change in stream {
                    await dirty.accumulate(change)
                    await consumption.record(rows: 1)
                }
            }
            tasks.append(task)
        }

        // Subscribe to blob changes. One task for the blob stream.
        let blobStream = source.observer.observeBlobs()
        let blobTask = Task {
            for await change in blobStream {
                await blobDirty.accumulate(change)
                await consumption.record(blobs: 1)
            }
        }
        tasks.append(blobTask)

        log.info("incrementalReplication: session started on \(schema.tables.count) tables + blob observer")
        return IncrementalReplicationSession(
            dirtySet: dirty,
            blobDirtySet: blobDirty,
            schema: schema,
            consumption: consumption,
            tasks: tasks
        )
    }

    /// Test-support event signal: waits for observer changes known to have been
    /// emitted since `start`, after their row/blob accumulation has returned.
    /// Counts consumption, including changes that resolve to table dirt rather
    /// than a named key; draining or restoring dirt does not change the counts.
    /// Returns false on cancellation or if the must-arrive watchdog expires.
    /// This test-support signal does not change replication behavior.
    package func waitForConsumedChanges(
        rows: Int = 0, blobs: Int = 0, timeout: Duration = .seconds(10)
    ) async -> Bool {
        await consumption.wait(rows: rows, blobs: blobs, timeout: timeout)
    }
}

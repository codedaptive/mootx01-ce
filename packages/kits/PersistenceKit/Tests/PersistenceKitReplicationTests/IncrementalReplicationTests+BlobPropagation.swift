// IncrementalReplicationTests+BlobPropagation.swift

import Testing
import Foundation
import SQLCipher
import PersistenceKitTestSupport
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
// @testable import for dirtySet (internal) and DirtySet.accumulate/count inspection.
@testable import PersistenceKitReplication

extension IncrementalReplicationTests {
    // MARK: - §10.B Blob propagation via incremental replication

    /// §10.B1 — Blob write propagates on next incremental sync, byte-identical.
    ///
    /// Start session, put a blob, sync → blob arrives at destination.
    @Test func incrementalBlobWritePropagates() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()

        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Put a blob on source. Observer fires put event.
        let blobKey = "incremental-blob-key"
        let blobBytes = Data([0xFE, 0xED, 0xFA, 0xCE])
        try await source.blobStore.put(key: blobKey, bytes: blobBytes)

        // Also insert a row so the dirty-set has something (sync requires non-empty).
        let rowID = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: rowID),
            conflictColumns: ["id"]
        )

        // Wait for consumption on both observer streams.
        #expect(await session.waitForConsumedChanges(rows: 1, blobs: 1), "the emitted observer changes must be consumed")

        let zeroCursor = ReplicationCursor(hlcWatermark: nil, rowsWritten: 0, auditEventsWritten: 0)
        let cursor = try await session.sync(from: source, to: destination, fromCursor: zeroCursor).cursor
        #expect(cursor.blobsWritten >= 1, "Incremental sync must propagate the blob put")

        let result = try await destination.blobStore.get(key: blobKey)
        #expect(result == blobBytes, "Blob at destination must be byte-identical to source")
    }

    /// §10.B2 — Blob delete propagates on next incremental sync.
    @Test func incrementalBlobDeletePropagates() async throws {
        let source = try await makeIncrementalInMemory()
        let destination = try await makeIncrementalInMemory()

        // Pre-populate blob on both source and destination (simulates prior full flush).
        let blobKey = "delete-me-blob"
        let blobBytes = Data([0x11, 0x22, 0x33])
        try await source.blobStore.put(key: blobKey, bytes: blobBytes)
        try await destination.blobStore.put(key: blobKey, bytes: blobBytes)

        // Start session after pre-population.
        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Delete the blob from source. Observer fires delete event.
        try await source.blobStore.delete(key: blobKey)

        // Insert a row to make dirty-set non-empty.
        let rowID = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: rowID),
            conflictColumns: ["id"]
        )

        #expect(await session.waitForConsumedChanges(rows: 1, blobs: 1), "the emitted observer changes must be consumed")

        let zeroCursor = ReplicationCursor(hlcWatermark: nil, rowsWritten: 0, auditEventsWritten: 0)
        let cursor = try await session.sync(from: source, to: destination, fromCursor: zeroCursor).cursor
        #expect(cursor.blobsWritten >= 1, "Incremental sync must propagate the blob delete")

        let result = try await destination.blobStore.get(key: blobKey)
        #expect(result == nil, "Deleted blob must be absent from destination after sync")
    }

    // MARK: - §10.B4 SQLite backend emits real blob change events

    /// §10.B4 — SQLiteObserver.observeBlobs() delivers live BlobChange events.
    ///
    /// Verifies that the SQLite backend emits real incremental blob events after
    /// putBlob and deleteBlob, rather than returning an empty stream.
    ///
    /// MECHANISM: putBlob/deleteBlob in SQLiteBackend call
    /// registry.notifyBlob(_:) after each successful write. observeBlobs()
    /// registers into the registry's blob-subscriber list and delivers those
    /// notifications as a live async stream.
    @Test func sqliteObserverDeliversRealBlobChangeEvents() async throws {
        let (source, _) = try await makeIncrementalSQLite()
        let destination = try await makeIncrementalInMemory()

        // Start session so blob observer is live before any blobs are written.
        let session = IncrementalReplicationSession.start(
            source: source,
            schema: IncSyntheticSchema.declaration
        )

        // Put a blob — the SQLite backend must emit a put event to the registry.
        let blobKey = "sqlite-obs-blob"
        let blobBytes = Data([0x01, 0x02, 0x03, 0x04])
        try await source.blobStore.put(key: blobKey, bytes: blobBytes)

        // Also insert a row so the row dirty-set is non-empty.
        let rowID = UUID()
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: rowID),
            conflictColumns: ["id"]
        )

        // Wait for consumption on both observer streams.
        #expect(await session.waitForConsumedChanges(rows: 1, blobs: 1), "the emitted observer changes must be consumed")

        // Blob dirty-set must contain the put event — proving the SQLite backend
        // emitted a real event rather than an empty stream.
        let blobCountAfterPut = await session.blobDirtySet.count()
        #expect(blobCountAfterPut >= 1,
                "SQLite blob observer must deliver the put event (got \(blobCountAfterPut))")

        // Sync — blob must replicate to destination.
        let zeroCursor = ReplicationCursor(hlcWatermark: nil, rowsWritten: 0, auditEventsWritten: 0)
        let cursor = try await session.sync(from: source, to: destination, fromCursor: zeroCursor).cursor
        #expect(cursor.blobsWritten >= 1, "Incremental sync on SQLite must propagate the blob put")

        let got = try await destination.blobStore.get(key: blobKey)
        #expect(got == blobBytes, "Blob at destination must be byte-identical to source")

        // Now delete the blob — must emit a delete event.
        try await source.blobStore.delete(key: blobKey)
        #expect(await session.waitForConsumedChanges(blobs: 2), "the emitted observer changes must be consumed")

        // Also dirty a row so sync proceeds.
        _ = try await source.rowStore.upsert(
            table: "items",
            values: itemRow(id: rowID, adjectiveBitmap: 0b1111),
            conflictColumns: ["id"]
        )
        #expect(await session.waitForConsumedChanges(rows: 2), "the emitted observer changes must be consumed")

        let cursor2 = try await session.sync(from: source, to: destination, fromCursor: cursor).cursor
        #expect(cursor2.blobsWritten >= 1, "Incremental sync on SQLite must propagate the blob delete")

        let gone = try await destination.blobStore.get(key: blobKey)
        #expect(gone == nil, "Deleted blob must be absent from destination after sync")
    }
}

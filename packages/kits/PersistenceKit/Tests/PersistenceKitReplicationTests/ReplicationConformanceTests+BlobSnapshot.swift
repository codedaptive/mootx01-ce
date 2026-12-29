// ReplicationConformanceTests+BlobSnapshot.swift

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitReplication
import PersistenceKitTestSupport

extension ReplicationConformanceTests {
    // MARK: - §9.B Blob copy — full snapshot

    /// §9.B1 — Full snapshot with N blobs: all N arrive at destination byte-identical.
    ///
    /// Inserts 5 blobs with distinct keys and payloads, flushes, hydrates into a fresh
    /// InMemory instance, and asserts every blob is present with the exact bytes.
    @Test func fullSnapshotCopiesAllBlobsByteIdentical() async throws {
        let source = try await makeConformanceInMemory()

        // Write 5 blobs with distinct keys and payloads.
        let blobPayloads: [(key: String, bytes: Data)] = [
            ("blob:alpha",   Data([0xDE, 0xAD, 0xBE, 0xEF])),
            ("blob:beta",    Data([0x01, 0x02, 0x03])),
            ("blob:gamma",   Data(repeating: 0xFF, count: 64)),
            ("blob:delta",   Data()),                          // zero-length blob
            ("blob:epsilon", Data("hello blob".utf8)),
        ]
        for pair in blobPayloads {
            try await source.blobStore.put(key: pair.key, bytes: pair.bytes)
        }

        // Flush to SQLite (cross-backend validates BlobStore.listKeys + get on SQLite).
        let sqlite = try await makeConformanceSQLite()

        let flushCursor = try await StorageReplicator.flush(
            from: source,
            into: sqlite,
            schema: SyntheticSchema.declaration
        )
        #expect(flushCursor.blobsWritten == blobPayloads.count,
                "Flush cursor must report all \(blobPayloads.count) blobs written")

        // Hydrate fresh InMemory from SQLite.
        let hydrated = try await makeConformanceInMemory()
        let hydrateCursor = try await StorageReplicator.hydrate(
            into: hydrated,
            from: sqlite,
            schema: SyntheticSchema.declaration
        )
        #expect(hydrateCursor.blobsWritten == blobPayloads.count,
                "Hydrate cursor must report all \(blobPayloads.count) blobs written")

        // Assert all blobs present and byte-identical.
        for pair in blobPayloads {
            let result = try await hydrated.blobStore.get(key: pair.key)
            #expect(result == pair.bytes,
                    "Blob '\(pair.key)' must be byte-identical after full-snapshot replication")
        }

        // Assert no extra keys were added.
        let keys = try await hydrated.blobStore.listKeys()
        #expect(keys.sorted() == blobPayloads.map(\.key).sorted(),
                "Destination blob key set must exactly match source")
    }

    /// §9.B2 — Idempotent second flush: no duplicate blobs created.
    @Test func fullSnapshotBlobCopyIsIdempotent() async throws {
        let source = try await makeConformanceInMemory()
        try await source.blobStore.put(key: "idempotent-key", bytes: Data([0xAB, 0xCD]))

        let sqlite = try await makeConformanceSQLite()

        // First flush.
        let c1 = try await StorageReplicator.flush(from: source, into: sqlite, schema: SyntheticSchema.declaration)
        #expect(c1.blobsWritten == 1)

        // Second flush — same source data, same destination.
        let c2 = try await StorageReplicator.flush(from: source, into: sqlite, schema: SyntheticSchema.declaration)
        #expect(c2.blobsWritten == 1)

        // Destination must have exactly 1 blob key (no duplicate).
        let keys = try await sqlite.blobStore.listKeys()
        #expect(keys.count == 1, "Second flush must not create duplicate blob keys")

        // Value must still be correct.
        let result = try await sqlite.blobStore.get(key: "idempotent-key")
        #expect(result == Data([0xAB, 0xCD]))
    }

    /// §9.B3 — Full snapshot with zero blobs: blobsWritten is 0, no error.
    @Test func fullSnapshotZeroBlobsProducesZeroCount() async throws {
        let source = try await makeConformanceInMemory()
        let destination = try await makeConformanceInMemory()
        // Source has rows but no blobs.
        _ = try await source.rowStore.upsert(
            table: "items",
            values: liveItemRow(),
            conflictColumns: ["id"]
        )
        let cursor = try await StorageReplicator.flush(
            from: source,
            into: destination,
            schema: SyntheticSchema.declaration
        )
        #expect(cursor.blobsWritten == 0, "No blobs in source must produce blobsWritten == 0")
    }
}

// SecurityHardeningTests.swift
//
// Security hardening tests (SQLite backend).
//
// SQL identifier injection guard: caller-supplied column names must be
//      rejected when they contain characters outside [A-Za-z_][A-Za-z0-9_]*.
//      A name like `id" FROM items; DROP TABLE items; --` can escape the
//      double-quote delimiter used in dynamically-constructed SELECT lists.
//
// SQLite blob observer isolation: blob change notifications must not be
//      delivered to observers when the enclosing SQLite transaction is rolled back.
//      Prior to the fix, `putBlob`/`deleteBlob` emitted `BlobChange` immediately
//      after the SQLite step — before COMMIT — so a ROLLBACK left observers
//      holding phantom-payload notifications.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - SQL Identifier Injection Guard

@Suite("SecurityHardeningTests — identifier guard", .persistenceScratchDirectory)
struct IdentifierGuardTests {

    /// A column name containing a double-quote character must be rejected before
    /// it is embedded in a dynamically-constructed SELECT list. The name
    /// `id" FROM items; DROP TABLE items; --` escapes the double-quote delimiter
    /// and alters the query.
    @Test func rejectsDoubleQuoteInColumnName() async throws {
        let storage = try securityHardeningMakeSQLiteStorage()
        try await storage.open(schema: simpleSchema())
        _ = try await storage.rowStore.insert(
            table: "items",
            values: ["id": .uuid(UUID()), "label": .text("ok"), "flags": .bitmap(0)]
        )
        let badName = #"id" FROM items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: badName)) {
            _ = try await queryProjected(storage.rowStore, table: "items", columns: [badName])
        }
    }

    /// Semicolons are a statement-separator injection vector and must be rejected.
    @Test func rejectsSemicolonInColumnName() async throws {
        let storage = try securityHardeningMakeSQLiteStorage()
        try await storage.open(schema: simpleSchema())
        let badName = "id; DROP TABLE items; --"
        await #expect(throws: StorageError.invalidIdentifier(name: badName)) {
            _ = try await queryProjected(storage.rowStore, table: "items", columns: [badName])
        }
    }

    /// Spaces are not in the safe-identifier charset and must be rejected.
    @Test func rejectsSpaceInColumnName() async throws {
        let storage = try securityHardeningMakeSQLiteStorage()
        try await storage.open(schema: simpleSchema())
        await #expect(throws: StorageError.invalidIdentifier(name: "my column")) {
            _ = try await queryProjected(storage.rowStore, table: "items", columns: ["my column"])
        }
    }

    /// An empty string is not a valid identifier and must be rejected.
    @Test func rejectsEmptyColumnName() async throws {
        let storage = try securityHardeningMakeSQLiteStorage()
        try await storage.open(schema: simpleSchema())
        await #expect(throws: StorageError.invalidIdentifier(name: "")) {
            _ = try await queryProjected(storage.rowStore, table: "items", columns: [""])
        }
    }

    /// A digit-leading name is not a valid SQL identifier (reserved for literals).
    @Test func rejectsDigitLeadingColumnName() async throws {
        let storage = try securityHardeningMakeSQLiteStorage()
        try await storage.open(schema: simpleSchema())
        await #expect(throws: StorageError.invalidIdentifier(name: "1id")) {
            _ = try await queryProjected(storage.rowStore, table: "items", columns: ["1id"])
        }
    }

    /// Valid column names within [A-Za-z_][A-Za-z0-9_]* must be accepted.
    @Test func acceptsValidColumnNames() async throws {
        let storage = try securityHardeningMakeSQLiteStorage()
        try await storage.open(schema: simpleSchema())
        let id = UUID()
        _ = try await storage.rowStore.insert(
            table: "items",
            values: ["id": .uuid(id), "label": .text("hello"), "flags": .bitmap(0)]
        )
        // All three schema columns are valid identifiers — must not throw.
        let rows = try await queryProjected(storage.rowStore, table: "items", columns: ["id", "label", "flags"])
        #expect(rows.count == 1)
        #expect(rows[0]["id"] == .uuid(id))
        #expect(rows[0]["label"] == .text("hello"))
    }

    /// Underscore-leading and underscore-containing names are valid identifiers.
    @Test func acceptsUnderscoreIdentifiers() async throws {
        let schema = SchemaDeclaration(
            kitID: "SecurityHardeningUnderscoreKit",
            version: 1,
            tables: [
                TableDeclaration(
                    name: "things",
                    columns: [.uuid("row_id"), .text("_label")],
                    primaryKey: ["row_id"]
                )
            ]
        )
        let storage = try securityHardeningMakeSQLiteStorage()
        try await storage.open(schema: schema)
        let id = UUID()
        _ = try await storage.rowStore.insert(
            table: "things",
            values: ["row_id": .uuid(id), "_label": .text("x")]
        )
        let rows = try await queryProjected(storage.rowStore, table: "things", columns: ["row_id", "_label"])
        #expect(rows.count == 1)
    }
}

// MARK: - SQLite Blob Observer Isolation

@Suite("SecurityHardeningTests — blob observer isolation", .timeLimit(.minutes(1)), .persistenceScratchDirectory)
struct BlobObserverIsolationTests {

    /// A blob written during a transaction that is subsequently rolled back
    /// must not be delivered to blob observers. Delivering the event would
    /// allow a sync engine to replicate payload that no longer exists in storage.
    @Test func rolledBackBlobWriteDoesNotFireObserver() async throws {
        let storage = try securityHardeningMakeSQLiteStorage()
        try await storage.open(schema: simpleSchema())

        let blobStream = storage.observer.observeBlobs()

        let blobKey = "blob-notify/\(UUID().uuidString)"

        // Run a transaction that puts a blob then throws — forcing rollback.
        struct ForcedRollback: Error {}
        do {
            try await storage.transaction { txn in
                try await txn.blobStore.put(key: blobKey, bytes: Data([0x01, 0x02, 0x03]))
                throw ForcedRollback()
            }
        } catch is ForcedRollback {}

        let marker = "marker-\(UUID().uuidString)"
        try await storage.blobStore.put(key: marker, bytes: Data())
        let winner = await firstDelivered(blobStream)

        #expect(
            winner?.key == marker,
            "Blob observer received an event for a rolled-back SQLite transaction"
        )

        // The blob itself must not exist in storage after the rollback.
        let stored = try await storage.blobStore.get(key: blobKey)
        #expect(stored == nil, "Rolled-back blob must not be readable from storage")
    }

    /// A blob written in a committed transaction MUST fire the observer.
    /// Confirms the buffering mechanism doesn't accidentally suppress all events.
    @Test func committedBlobWriteFiresObserver() async throws {
        let storage = try securityHardeningMakeSQLiteStorage()
        try await storage.open(schema: simpleSchema())

        let blobStream = storage.observer.observeBlobs()

        let blobKey = "blob-notify/committed/\(UUID().uuidString)"
        try await storage.transaction { txn in
            try await txn.blobStore.put(key: blobKey, bytes: Data([0xAB, 0xCD]))
        }

        let change = await firstDelivered(blobStream)

        #expect(change != nil, "Committed blob put must fire the blob observer")
        #expect(change?.key == blobKey)
        #expect(change?.event == .put)
    }

    /// A blob deleted during a rolled-back transaction must not fire a delete event,
    /// and the blob must still be readable after the rollback.
    @Test func rolledBackBlobDeleteDoesNotFireObserver() async throws {
        let storage = try securityHardeningMakeSQLiteStorage()
        try await storage.open(schema: simpleSchema())

        let blobKey = "blob-notify/delete/\(UUID().uuidString)"
        // Pre-insert the blob outside any transaction.
        try await storage.blobStore.put(key: blobKey, bytes: Data([0xFF]))

        let blobStream = storage.observer.observeBlobs()

        // Roll back a transaction that deletes the blob.
        struct ForcedRollback: Error {}
        do {
            try await storage.transaction { txn in
                try await txn.blobStore.delete(key: blobKey)
                throw ForcedRollback()
            }
        } catch is ForcedRollback {}

        let marker = "marker-\(UUID().uuidString)"
        try await storage.blobStore.put(key: marker, bytes: Data())
        let winner = await firstDelivered(blobStream)

        #expect(
            winner?.key == marker,
            "Blob observer received a delete event for a rolled-back SQLite transaction"
        )

        // Blob must still exist after the rollback.
        let stored = try await storage.blobStore.get(key: blobKey)
        #expect(stored != nil, "Blob must still exist after transaction rollback")
    }

    /// A blob deleted in a committed transaction must fire exactly one delete event
    /// for its key, and only after the COMMIT. The put that created the blob runs
    /// before the subscription, so it cannot reach this stream.
    @Test func committedBlobDeleteFiresObserver() async throws {
        let storage = try securityHardeningMakeSQLiteStorage()
        try await storage.open(schema: simpleSchema())

        let blobKey = "blob-notify/committed-delete/\(UUID().uuidString)"
        // Seed the blob outside any transaction, before subscribing.
        try await storage.blobStore.put(key: blobKey, bytes: Data([0xFF]))

        let blobStream = storage.observer.observeBlobs()

        try await storage.transaction { txn in
            try await txn.blobStore.delete(key: blobKey)
            // Buffered until COMMIT: nothing may be delivered inside the transaction.
            let early = await awaitBlobChanges(blobStream, storage: storage)
            #expect(early.isEmpty, "blob delete delivered before the commit: \(early.count) change(s)")
        }

        let changes = await awaitBlobChanges(blobStream, storage: storage)
        let deletes = changes.filter { $0.key == blobKey && $0.event == .delete }
        #expect(deletes.count == 1, "expected exactly one delete for \(blobKey) after commit, got \(deletes.count)")
        #expect(changes.count == 1, "only the commit's delete may be delivered: \(changes.count) change(s)")
        let stored = try await storage.blobStore.get(key: blobKey)
        #expect(stored == nil, "Committed blob delete must remove the blob")
    }
}

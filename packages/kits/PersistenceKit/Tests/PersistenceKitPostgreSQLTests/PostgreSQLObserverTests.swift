// PostgreSQLObserverTests.swift
//
// The PostgreSQL change observer (pk-observer-pg-parity; SPEC B-11, B-13, B-14,
// K-354 note 3, K-428). Two kinds of case:
//
// - Server-free (T1, T2): the storage is built on a URL that is never dialled.
//   Nothing connects, so these run without POSTGRES_TEST_URL. They fail before the
//   fix: NoOpObserver finishes its streams at once.
// - Live (G1 to G11, and the transaction and undeclared row_id cases after G11): each
//   runs on its own database through .freshPostgreSQLDatabase.
//   Without POSTGRES_TEST_URL the runner reports each as skipped rather than
//   passing it silently, unless POSTGRES_TEST_REQUIRED is exactly 1, when each
//   fails on the missing URL (.enabled(if: liveTestsNotSkipped) and the trait).
// - Internal units (T3 to T5): the change buffer and the row-key rules, reached
//   through @testable import. The storage calls them on every write.
//
// Ordered markers close each observation phase. Stream waits have no absence
// windows; the suite time limit is a hang guard for an observer that loses a marker.

@testable import PersistenceKitPostgreSQL
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import Testing

@Suite("PostgreSQLObserverTests", .timeLimit(.minutes(5)))
struct PostgreSQLObserverTests {

    // MARK: - Server-free

    /// T1 (SPEC B-11, K-354 note 3). The row stream stays open after `observe`
    /// returns: an injected marker is its first arrival, with no database write.
    @Test func postgresObserveStreamStaysOpenAfterSubscribe() async {
        let storage = Self.unusedStorage()
        let stream = storage.observer.observe(table: "items", events: [.insert, .update, .delete])
        let marker = UUID()
        storage.backend.observerRegistry.deliver(.row(TableChange(table: "items", event: .insert, rowKey: marker)))
        var iterator = stream.makeAsyncIterator()
        let arrival = await iterator.next()
        await storage.close()
        #expect(arrival?.rowKey == marker && arrival?.event == .insert,
                "the row stream must stay open and deliver the injected marker first (B-11)")
    }

    /// T2 (SPEC B-11). The blob stream stays open after `observeBlobs` returns:
    /// an injected marker is its first arrival, with no put or delete made.
    @Test func postgresObserveBlobsStreamStaysOpenAfterSubscribe() async {
        let storage = Self.unusedStorage()
        let stream = storage.observer.observeBlobs()
        let marker = UUID().uuidString
        storage.backend.observerRegistry.deliver(.blob(BlobChange(key: marker, event: .put)))
        var iterator = stream.makeAsyncIterator()
        let arrival = await iterator.next()
        await storage.close()
        #expect(arrival?.key == marker && arrival?.event == .put,
                "the blob stream must stay open and deliver the injected marker first (B-11)")
    }

    // MARK: - Live (POSTGRES_TEST_URL)

    /// G1 (SPEC B-11, commit-time delivery). A write rolled back inside `transaction`
    /// is never delivered. The committed write after it is the only change the
    /// subscriber sees.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresRolledBackWriteIsNotDelivered() async throws {
        try await withLiveStorage { storage in
            let collected = storage.observer.observe(table: "items", events: [.insert])
            let rolled = UUID(), marker = UUID()
            await #expect(throws: PGObserverRolledBack.self) {
                try await storage.transaction { txn in
                    try await insertItem(txn.rowStore, rolled, "rolled")
                    throw PGObserverRolledBack()
                }
            }
            try await insertItem(storage.rowStore, marker, "marker")
            let changes = await pgObserverAwait(collected, on: storage)
            #expect(changes.map(\.rowKey) == [Optional(marker)],
                    "observers must see only the committed write; delivered \(changes.map { $0.rowKey?.uuidString ?? "none" })")
        }
    }

    /// G2 (SPEC B-11, commit-time delivery). A transaction of five inserts notifies
    /// once per insert, in write order, and only after the commit.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresCommitDeliversOnceInOrder() async throws {
        try await withLiveStorage { storage in
            let collected = storage.observer.observe(table: "items", events: [.insert])
            let ids = (0..<5).map { _ in UUID() }
            try await storage.transaction { txn in
                for id in ids { try await insertItem(txn.rowStore, id, "v") }
                // The registry marker arrives while transaction writes must stay buffered.
                let marker = UUID()
                storage.backend.observerRegistry.deliver(.row(TableChange(table: "items", event: .insert, rowKey: marker)))
                let early = await pgObserverAwait(collected, until: { $0.rowKey == marker })
                #expect(early.map(\.rowKey) == [Optional(marker)],
                        "only the marker may arrive before the commit: \(early.count) change(s)")
            }
            let changes = await pgObserverAwait(collected, on: storage)
            #expect(changes.map(\.rowKey) == ids.map { Optional($0) },
                    "committed writes must notify once each, in write order; got \(changes.count) change(s)")
        }
    }

    /// G3 (R1, SPEC B-11, B-20). A multi-row update that matches three rows emits
    /// three changes, one per row, each with that row's key and its post-update row,
    /// as `query` returns it.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresMultiRowUpdateEmitsPerRowKeys() async throws {
        try await withLiveStorage { storage in
            let keys = (0..<3).map { _ in UUID() }
            for key in keys { try await insertItem(storage.rowStore, key, "before") }
            let collected = storage.observer.observe(table: "items", events: [.update])
            let matched = try await storage.rowStore.update(
                table: "items", values: ["val": .text("after")], where: valIs("before"))
            #expect(matched == 3, "the update must match 3 rows, matched \(matched)")
            let changes = await pgObserverAwait(collected, on: storage, event: .update)
            #expect(changes.count == 3, "one change per matched row, got \(changes.count)")
            #expect(changes.allSatisfy { $0.event == .update }, "every change must be an update")
            #expect(changes.allSatisfy { $0.rowKey != nil }, "no change may come without a row key")
            #expect(Set(changes.compactMap(\.rowKey)) == Set(keys),
                    "the changes must carry the three matched rows' keys")
            let stored = try await storage.rowStore.query(
                table: "items", where: valIs("after"), orderBy: [], limit: nil, offset: nil)
            let rowsByKey = Dictionary(uniqueKeysWithValues: stored.compactMap { row -> (UUID, [String: TypedValue])? in
                guard case .uuid(let key) = row.values["id"] else { return nil }
                return (key, row.values)
            })
            for change in changes {
                let row = change.rowKey.flatMap { rowsByKey[$0] }
                #expect(row != nil && change.values == row,
                        "each change must carry its row's post-update values \(String(describing: row)); carried \(String(describing: change.values))")
            }
        }
    }

    /// G4 (R1, SPEC B-11). A multi-row delete that removes three rows emits three
    /// changes, one per row, and each carries that row's key.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresMultiRowDeleteEmitsPerRowKeys() async throws {
        try await withLiveStorage { storage in
            let keys = (0..<3).map { _ in UUID() }
            for key in keys { try await insertItem(storage.rowStore, key, "doomed") }
            let collected = storage.observer.observe(table: "items", events: [.delete])
            let removed = try await storage.rowStore.delete(table: "items", where: valIs("doomed"))
            #expect(removed == 3, "the delete must remove 3 rows, removed \(removed)")
            let changes = await pgObserverAwait(collected, on: storage, event: .delete)
            #expect(changes.count == 3, "one change per removed row, got \(changes.count)")
            #expect(changes.allSatisfy { $0.event == .delete }, "every change must be a delete")
            #expect(changes.allSatisfy { $0.rowKey != nil }, "no change may come without a row key")
            #expect(Set(changes.compactMap(\.rowKey)) == Set(keys),
                    "the changes must carry the three removed rows' keys")
        }
    }

    /// G5 (R4, SPEC B-11). A blob put and a blob delete both reach the blob
    /// subscriber, in that order.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresBlobPutAndDeleteAreDelivered() async throws {
        try await withLiveStorage { storage in
            let collected = storage.observer.observeBlobs()
            try await storage.blobStore.put(key: "h1", bytes: Data("one".utf8))
            try await storage.blobStore.delete(key: "h1")
            let changes = await pgObserverAwait(collected, on: storage)
            #expect(changes.map(\.event) == [BlobEvent.put, .delete],
                    "a put then a delete must both arrive, in order; got \(changes.map(\.event))")
            #expect(changes.map(\.key) == ["h1", "h1"], "both changes must name the blob key")
        }
    }

    /// G6 (R3, R4, SPEC B-11). A blob put rolled back inside `transaction` is never
    /// delivered. The committed put after it is the only blob change seen.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresRolledBackBlobPutIsNotDelivered() async throws {
        try await withLiveStorage { storage in
            let collected = storage.observer.observeBlobs()
            await #expect(throws: PGObserverRolledBack.self) {
                try await storage.transaction { txn in
                    try await txn.blobStore.put(key: "rolled", bytes: Data("x".utf8))
                    throw PGObserverRolledBack()
                }
            }
            try await storage.blobStore.put(key: "marker", bytes: Data("m".utf8))
            let changes = await pgObserverAwait(collected, on: storage)
            #expect(changes.map(\.key) == ["marker"],
                    "observers must see only the committed put; delivered \(changes.map(\.key))")
        }
    }
}

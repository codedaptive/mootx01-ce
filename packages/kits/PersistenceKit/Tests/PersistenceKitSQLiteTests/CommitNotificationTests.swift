// CommitNotificationTests.swift
//
// Row change notifications are delivered at
// commit, not at write time. Inside a transaction, every row write's
// notification is buffered. After the COMMIT succeeds they are delivered in
// write order, once. A rollback discards them, so an observer never reacts
// to a write that did not happen.
//
// Runs on SQLite and InMemory (PERSISTENCEKIT_SPEC B-2a, change notifications
// at commit).

import Testing
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import PersistenceKitInMemory
import PersistenceKitTestSupport

@Suite("CommitNotificationTests", .timeLimit(.minutes(1)), .persistenceScratchDirectory)
struct CommitNotificationTests {

    @Test("a rolled-back transaction notifies nothing", arguments: GateBackend.allCases)
    func rollbackNotifiesNothing(_ backend: GateBackend) async throws {
        let storage = try await makeStorage(backend)
        let stream = storage.observer.observe(table: "items", events: [.insert])
        let rolledA = UUID(), rolledB = UUID(), marker = UUID()
        await #expect(throws: CommitNotificationRolledBack.self) {
            try await storage.transaction { _ in
                try await insert(storage, rolledA)
                try await insert(storage, rolledB)
                throw CommitNotificationRolledBack()
            }
        }
        // A committed write after the rollback: once its notification is in,
        // anything the rolled-back writes produced would have arrived first.
        try await insert(storage, marker)
        let seen = await rowChanges(stream, storage: storage).compactMap(\.rowKey)
        #expect(seen == [marker], "observers saw rolled-back writes: \(seen)")
    }

    @Test("a committed transaction notifies once, in write order, after the commit",
          arguments: GateBackend.allCases)
    func commitNotifiesInOrderAfterCommit(_ backend: GateBackend) async throws {
        let storage = try await makeStorage(backend)
        let stream = storage.observer.observe(table: "items", events: [.insert])
        let ids = (0..<5).map { _ in UUID() }
        try await storage.transaction { _ in
            for id in ids { try await insert(storage, id) }
            // Still inside the transaction: nothing may have been delivered.
            let early = await rowChanges(stream, storage: storage).compactMap(\.rowKey)
            #expect(early.isEmpty, "notifications were delivered before the commit: \(early)")
        }
        let seen = await rowChanges(stream, storage: storage).compactMap(\.rowKey)
        #expect(seen == ids, "committed writes must notify in write order")
        #expect(seen == ids, "each committed write must notify exactly once")
    }

    // MARK: - R-256 item 1: every observer stream delivers every change

    /// R-256 item 1. One transaction of 1,100 inserts is one commit, so every
    /// change is held until the commit, and the subscriber reads only after
    /// `transaction` returns. The stream must still deliver all 1,100, in insert order.
    @Test("one transaction of 1,100 inserts delivers every change", arguments: GateBackend.allCases)
    func oneTransactionOf1100InsertsDeliversEveryChange(_ backend: GateBackend) async throws {
        let storage = try await makeStorage(backend)
        let stream = storage.observer.observe(table: "items", events: [.insert])
        let ids = (0..<Self.r256ChangeCount).map { _ in UUID() }
        try await storage.transaction { _ in
            for id in ids { try await insert(storage, id) }
        }
        let changes = await rowChanges(stream, storage: storage)
        #expect(changes.count == ids.count, "delivered \(changes.count) of \(ids.count) changes")
        let inOrder = changes.map(\.rowKey) == ids.map { Optional($0) }
        #expect(inOrder, "the delivered keys must be the inserted keys, in insert order")
    }

    /// R-256 item 1, blob side. Both backends hold blob notifications inside a
    /// transaction until its commit, so 1,100 puts in one transaction are one
    /// commit. The subscriber reads only after `transaction` returns; all 1,100
    /// keys must arrive, in put order.
    @Test("blob changes beyond 1,024 are all delivered", arguments: GateBackend.allCases)
    func blobChangesBeyond1024AreAllDelivered(_ backend: GateBackend) async throws {
        let storage = try await makeStorage(backend)
        let stream = storage.observer.observeBlobs()
        let keys = (0..<Self.r256ChangeCount).map { _ in "r256-\(UUID().uuidString)" }
        try await storage.transaction { _ in
            for key in keys { try await storage.blobStore.put(key: key, bytes: Data(key.utf8)) }
        }
        let marker = await blobMarker(storage)
        let changes = await readChanges(stream, until: { $0.key == marker })
        #expect(changes.count == keys.count, "delivered \(changes.count) of \(keys.count) blob changes")
        #expect(changes.map(\.key) == keys, "the delivered blob keys must be the put keys, in put order")
    }

    // MARK: - K-258: observer registration and delivery order (PERSISTENCEKIT_SPEC B-11)

    /// K-258 (PERSISTENCEKIT_SPEC B-11): `observe` registers its subscriber before
    /// it returns, so a change written right after it returns reaches that
    /// subscriber. A subscription registered by a later Task can miss the write.
    @Test("a change written right after observe reaches that subscriber",
          arguments: GateBackend.allCases)
    func observeDeliversChangeWrittenRightAfterSubscribing(_ backend: GateBackend) async throws {
        let storage = try await makeStorage(backend)
        for round in 1...Self.k258Rounds {
            let stream = storage.observer.observe(table: "items", events: [.insert])
            let id = UUID()
            try await insert(storage, id)
            _ = await rowMarker(storage)
            switch await firstArrival(stream) {
            case .element(let change):
                if change.rowKey != id || change.event != .insert {
                    Issue.record("round \(round) of \(Self.k258Rounds): the first change was \(change.event) of \(change.rowKey?.uuidString ?? "none"); expected the insert of \(id) written right after observe returned")
                    return
                }
            case .finished:
                Issue.record("round \(round) of \(Self.k258Rounds): the stream finished before the insert of \(id) written right after observe returned")
                return
            }
        }
    }

    /// K-258 (PERSISTENCEKIT_SPEC B-11): a change committed before `observe` is
    /// called is not delivered to the subscriber that `observe` returns. Only a
    /// change written after the subscription is registered may reach it.
    @Test("a change committed before observe is not delivered to that subscriber",
          arguments: GateBackend.allCases)
    func observeOmitsChangeCommittedBeforeSubscribing(_ backend: GateBackend) async throws {
        let storage = try await makeStorage(backend)
        for round in 1...Self.k258CommittedRounds {
            let before = UUID(), after = UUID()
            try await insert(storage, before)
            let stream = storage.observer.observe(table: "items", events: [.insert])
            try await insert(storage, after)
            _ = await rowMarker(storage)
            switch await firstArrival(stream) {
            case .element(let change):
                if change.rowKey != after || change.event != .insert {
                    Issue.record("round \(round) of \(Self.k258CommittedRounds): the first change was \(change.event) of \(change.rowKey?.uuidString ?? "none"); expected the insert of \(after), since the insert of \(before) was committed before observe was called")
                    return
                }
            case .finished:
                Issue.record("round \(round) of \(Self.k258CommittedRounds): the stream finished before the insert of \(after) written after observe was called")
                return
            }
        }
    }

    /// K-258 (PERSISTENCEKIT_SPEC B-11): `observeBlobs` registers its subscriber
    /// before it returns, so a blob put written right after it returns reaches
    /// that subscriber.
    @Test("a blob put right after observeBlobs reaches that subscriber",
          arguments: GateBackend.allCases)
    func observeBlobsDeliversBlobWrittenRightAfterSubscribing(_ backend: GateBackend) async throws {
        let storage = try await makeStorage(backend)
        for round in 1...Self.k258Rounds {
            let stream = storage.observer.observeBlobs()
            let key = "k258-\(round)-\(UUID().uuidString)"
            try await storage.blobStore.put(key: key, bytes: Data(key.utf8))
            _ = await blobMarker(storage)
            switch await firstArrival(stream) {
            case .element(let change):
                if change.key != key || change.event != .put {
                    Issue.record("round \(round) of \(Self.k258Rounds): the first blob change was \(change.event) of \(change.key); expected the put of \(key) written right after observeBlobs returned")
                    return
                }
            case .finished:
                Issue.record("round \(round) of \(Self.k258Rounds): the blob stream finished before the put of \(key) written right after observeBlobs returned")
                return
            }
        }
    }

    /// K-258 (PERSISTENCEKIT_SPEC B-11): a blob put committed before `observeBlobs`
    /// is called is not delivered to the subscriber that it returns. Only a put
    /// made after the subscription is registered may reach it. Delivery is in
    /// order, so the first blob change seen must be the later put.
    @Test("a blob put committed before observeBlobs is not delivered to that subscriber",
          arguments: GateBackend.allCases)
    func observeBlobsOmitsBlobCommittedBeforeSubscribing(_ backend: GateBackend) async throws {
        let storage = try await makeStorage(backend)
        for round in 1...Self.k258CommittedRounds {
            let before = "before-\(round)-\(UUID().uuidString)"
            let after = "after-\(round)-\(UUID().uuidString)"
            try await storage.blobStore.put(key: before, bytes: Data(before.utf8))
            let stream = storage.observer.observeBlobs()
            try await storage.blobStore.put(key: after, bytes: Data(after.utf8))
            _ = await blobMarker(storage)
            switch await firstArrival(stream) {
            case .element(let change):
                if change.key != after || change.event != .put {
                    Issue.record("round \(round) of \(Self.k258CommittedRounds): the first blob change was \(change.event) of \(change.key); expected the put of \(after), since the put of \(before) was committed before observeBlobs was called")
                    return
                }
            case .finished:
                Issue.record("round \(round) of \(Self.k258CommittedRounds): the blob stream finished before the put of \(after) written after observeBlobs was called")
                return
            }
        }
    }
}

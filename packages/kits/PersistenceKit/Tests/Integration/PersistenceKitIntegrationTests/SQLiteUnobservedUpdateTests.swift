// SQLiteUnobservedUpdateTests.swift
//
// An update nobody observes (PERSISTENCEKIT_SPEC B-11, SQLite). With no
// subscription naming the table with `update` and no all-tables subscription,
// the update skips the pre-read: it writes the same rows and returns the same
// count, and a stored cell the pre-read cannot decode does not refuse it. An
// observed table keeps the full path. A subscriber registered before COMMIT
// gets one key-only update change per updated row.
//
// Every case stores row A ("a", corrupt `owner_id`), row B ("a") and row C
// ("b"), and most cases update the rows tagged "a". A case that expects a
// subscriber to get nothing inserts a marker row the subscriber does see, and
// reads up to it.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite

@Suite(.timeLimit(.minutes(1)), .persistenceScratchDirectory)
struct SQLiteUnobservedUpdateTests {
    /// A subscription present when the update runs.
    enum Watcher: String, Sendable {
        case none, otherTableUpdate, sameTableInsertDelete, sameTableUpdate, allTables
    }

    @Test(arguments: [Watcher.none, .otherTableUpdate, .sameTableInsertDelete])
    func unobservedUpdateSkipsThePreRead(_ watcher: Watcher) async throws {
        let storage = try await makeStorage()
        let stream = try await subscribe(watcher, storage)
        let updated = try await storage.rowStore.update(table: "things", values: ["name": .text("after")], where: tagA)
        #expect(updated == 2, "two of three rows are tagged a")
        #expect(try await storedNames(storage) == [Self.rowA: "after", Self.rowB: "after", Self.rowC: "before"])
        if let stream {
            let marker = watcher == .otherTableUpdate ? "others" : "things"
            #expect(try await changesBeforeMarker(stream, storage, table: marker).isEmpty)
        }
        await storage.close()
    }

    @Test(arguments: [Watcher.sameTableUpdate, .allTables])
    func observedUpdateRefusesACorruptStoredCell(_ watcher: Watcher) async throws {
        let storage = try await makeStorage()
        let stream = try await subscribe(watcher, storage)
        await #expect {
            try await storage.rowStore.update(table: "things", values: ["name": .text("after")], where: tagA)
        } throws: { error in
            guard case StorageError.corruptStoredValue(let table, let column, let text) = error else { return false }
            return table == "things" && column == "owner_id" && text == "not-a-uuid"
        }
        #expect(try await storedNames(storage) == [Self.rowA: "before", Self.rowB: "before", Self.rowC: "before"])
        withExtendedLifetime(stream) {}
        await storage.close()
    }

    @Test(arguments: [Watcher.sameTableUpdate, .allTables])
    func observedUpdateDeliversTheFullChange(_ watcher: Watcher) async throws {
        let storage = try await makeStorage()
        let stream = try #require(try await subscribe(watcher, storage))
        let updated = try await storage.rowStore.update(table: "things", values: ["name": .text("after")],
            where: .eq(Column(table: "things", name: "tag"), .text("b")))
        #expect(updated == 1)
        let updates = try await changesBeforeMarker(stream, storage, table: "things").filter { $0.event == .update }
        #expect(updates.count == 1)
        #expect(updates.first?.rowKey == Self.rowC)
        #expect(updates.first?.changedColumns == ["name"])
        #expect(updates.first?.values?["name"] == .text("after"))
        await storage.close()
    }

    @Test func unobservedUpdateInABlockCommitsTheSameRowsAndCount() async throws {
        let storage = try await makeStorage()
        let updated = try await storage.transaction { txn in
            try await txn.rowStore.update(table: "things", values: ["name": .text("after")], where: tagA)
        }
        #expect(updated == 2)
        #expect(try await storedNames(storage) == [Self.rowA: "after", Self.rowB: "after", Self.rowC: "before"])
        await storage.close()
    }

    @Test func subscriberBeforeCommitGetsOneKeyOnlyChangePerRow() async throws {
        let storage = try await makeStorage()
        let registered = RegisteredStream()
        let updated = try await storage.transaction { txn in
            let count = try await txn.rowStore.update(table: "things", values: ["name": .text("after")], where: tagA)
            await registered.set(storage.observer.observe(table: "things", events: [.insert, .update]))
            return count
        }
        #expect(updated == 2)
        let stream = try #require(await registered.stream)
        let seen = try await changesBeforeMarker(stream, storage, table: "things")
        #expect(seen.count == 2, "one change per updated row; got \(seen.count)")
        #expect(Set(seen.compactMap(\.rowKey)) == [Self.rowA, Self.rowB])
        for change in seen {
            #expect(change.event == .update)
            #expect(change.values == nil)
            #expect(change.changedColumns == nil)
            #expect(change.origin == .local)
            #expect(change.hlc == nil)
        }
        await storage.close()
    }
}

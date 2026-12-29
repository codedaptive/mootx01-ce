// PostgreSQLUpdateCarriesRowTests.swift
//
// PostgreSQL `update(where:)` carries its returned row (PERSISTENCEKIT_SPEC B-20,
// S-245, S-298 Q1), on the pooled and the transaction paths: `values` is the
// declared columns, decoded as the read path decodes them, plus the key column.
// It equals what `query` returns for that row on a declared plaintext table; an
// undeclared table keyed by `row_id` carries `["row_id": ...]` only.
// `changedColumns` stays nil. No match, a failed write and a rolled-back
// transaction record no change.
//
// Live cases: `.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped)` with
// `.freshPostgreSQLDatabase`, as PostgreSQLObserverTests gates them. Each case
// subscribes before its writes and ends with a marker insert on the same table;
// the changes delivered before the marker's insert are the case's whole output.
// Rust twins: `rust/tests/update_carries_row_tests/` (R-14).

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

// Hang guard for a marker that a defective observer never delivers.
@Suite("PostgreSQLUpdateCarriesRowTests", .timeLimit(.minutes(5)))
struct PostgreSQLUpdateCarriesRowTests {

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresUpdateCarriesPostUpdateRowPerRow() async throws {
        try await withLiveStorage { storage in
            let keys = (0..<3).map { _ in UUID() }
            for (i, key) in keys.enumerated() {
                try await insertItem(storage.rowStore, key, body: "body-\(i)", n: Int64(i * 10), tag: "a")
            }
            let seen = try await changes(on: storage, table: "items") {
                let updated = try await storage.rowStore.update(
                    table: "items", values: ["tag": .text("b")], where: tagIs("a"))
                #expect(updated == 3)
            }
            let updates = seen.filter { $0.event == .update }
            #expect(updates.count == 3, "one change per matched row, got \(updates.count)")
            #expect(Set(updates.compactMap(\.rowKey)) == Set(keys))
            try await expectEachChangeCarriesItsRow(updates, storage)
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresUpdateMatchingNoRowEmitsNoChange() async throws {
        try await withLiveStorage { storage in
            try await insertItem(storage.rowStore, UUID(), body: "x", n: 1, tag: "a")
            let seen = try await changes(on: storage, table: "items") {
                let updated = try await storage.rowStore.update(
                    table: "items", values: ["tag": .text("b")], where: tagIs("none"))
                #expect(updated == 0)
            }
            #expect(seen.isEmpty, "an update matching no row records no change; got \(seen.map(\.event))")
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresFailedUpdateEmitsNoChange() async throws {
        try await withLiveStorage { storage in
            let first = UUID(), second = UUID()
            try await insertItem(storage.rowStore, first, body: "one", n: 1, tag: "a")
            try await insertItem(storage.rowStore, second, body: "two", n: 2, tag: "b")
            let seen = try await changes(on: storage, table: "items") {
                // Rewriting the first row's key to the second's violates the primary key.
                await #expect(throws: (any Error).self) {
                    try await storage.rowStore.update(
                        table: "items", values: ["id": .uuid(second)], where: idIs(first))
                }
            }
            #expect(seen.isEmpty, "a failed update records no change; got \(seen.map(\.event))")
            #expect(try await stored(storage, "items", idIs(first)).count == 1, "the failed write left the row")
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresRolledBackUpdateEmitsNoChange() async throws {
        try await withLiveStorage { storage in
            let key = UUID()
            try await insertItem(storage.rowStore, key, body: "x", n: 1, tag: "a")
            let predicate = idIs(key)
            let seen = try await changes(on: storage, table: "items") {
                await #expect(throws: PGUpdateCarriesRowRolledBack.self) {
                    try await storage.transaction { txn in
                        _ = try await txn.rowStore.update(table: "items", values: ["tag": .text("b")], where: predicate)
                        throw PGUpdateCarriesRowRolledBack()
                    }
                }
            }
            #expect(seen.isEmpty, "a rolled-back update records no change; got \(seen.map(\.event))")
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresCommittedTransactionUpdateCarriesRow() async throws {
        try await withLiveStorage { storage in
            let keys = [UUID(), UUID()]
            for (i, key) in keys.enumerated() {
                try await insertItem(storage.rowStore, key, body: "body-\(i)", n: Int64(i), tag: "a")
            }
            let predicate = tagIs("a")
            let seen = try await changes(on: storage, table: "items") {
                let updated = try await storage.transaction { txn in
                    try await txn.rowStore.update(table: "items", values: ["n": .int(99)], where: predicate)
                }
                #expect(updated == 2)
            }
            let updates = seen.filter { $0.event == .update }
            #expect(updates.count == 2, "the committed transaction delivers one change per row, got \(updates.count)")
            #expect(Set(updates.compactMap(\.rowKey)) == Set(keys))
            try await expectEachChangeCarriesItsRow(updates, storage)
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresUpdateRewritingPrimaryKeyCarriesPostUpdateRowAndKey() async throws {
        try await withLiveStorage { storage in
            let old = UUID(), new = UUID()
            try await insertItem(storage.rowStore, old, body: "kept", n: 7, tag: "a")
            let seen = try await changes(on: storage, table: "items") {
                let updated = try await storage.rowStore.update(
                    table: "items", values: ["id": .uuid(new), "tag": .text("b")], where: idIs(old))
                #expect(updated == 1)
            }
            let updates = seen.filter { $0.event == .update }
            #expect(updates.map(\.rowKey) == [Optional(new)], "the change carries the post-update key")
            let row = try await stored(storage, "items", idIs(new))
            #expect(row.count == 1)
            #expect(updates.first?.values == row.first,
                    "the change must carry the post-update row \(String(describing: row.first)); carried \(String(describing: updates.first?.values))")
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresTextPrimaryKeyUpdateCarriesRowUnderDeleteKey() async throws {
        try await withLiveStorage { storage in
            let ids = ["fact-not-a-uuid", "A1B2C3D4-E5F6-4A7B-8C9D-0E1F2A3B4C5D"]
            var postUpdate: [String: [[String: TypedValue]]] = [:]
            let seen = try await changes(on: storage, table: "facts") {
                for id in ids {
                    _ = try await storage.rowStore.insert(table: "facts", values: ["id": .text(id), "body": .text("before")])
                    _ = try await storage.rowStore.update(table: "facts", values: ["body": .text("after")], where: factIDIs(id))
                    postUpdate[id] = try await stored(storage, "facts", factIDIs(id))
                    _ = try await storage.rowStore.delete(table: "facts", where: factIDIs(id))
                }
            }
            for (index, id) in ids.enumerated() {
                let ofRow = Array(seen.dropFirst(index * 3).prefix(3))
                #expect(ofRow.map(\.event) == [.insert, .update, .delete],
                        "\(id): insert, update and delete each record one change; got \(ofRow.map(\.event))")
                guard ofRow.count == 3 else { continue }
                let insertKey = try #require(ofRow[0].rowKey)
                #expect(ofRow[1].rowKey == insertKey, "\(id): the update key must be the insert key")
                #expect(ofRow[2].rowKey == insertKey, "\(id): the delete key must be the insert key")
                #expect(ofRow[1].values == postUpdate[id]?.first,
                        "\(id): the update carries the post-update row; carried \(String(describing: ofRow[1].values))")
            }
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresTextPrimaryKeyRewriteEmitsUnderDeleteKey() async throws {
        try await withLiveStorage { storage in
            _ = try await storage.rowStore.insert(table: "facts", values: ["id": .text("fact-old"), "body": .text("b")])
            var postUpdate: [[String: TypedValue]] = []
            let seen = try await changes(on: storage, table: "facts") {
                let updated = try await storage.rowStore.update(
                    table: "facts", values: ["id": .text("fact-new")], where: factIDIs("fact-old"))
                #expect(updated == 1)
                postUpdate = try await stored(storage, "facts", factIDIs("fact-new"))
                _ = try await storage.rowStore.delete(table: "facts", where: factIDIs("fact-new"))
            }
            #expect(seen.map(\.event) == [.update, .delete],
                    "the rewrite and the delete each record one change; got \(seen.map(\.event))")
            let newKey = RowKeyDerivation.deterministicRowKey(from: "fact-new")
            #expect(seen.map(\.rowKey) == [Optional(newKey), Optional(newKey)],
                    "the rewrite emits under the post-update key, the key the delete of that row announces")
            #expect(postUpdate.count == 1)
            #expect(seen.first(where: { $0.event == .update })?.values == postUpdate.first,
                    "the rewrite carries the post-update row")
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresUpdateCarriesPostUpdateGeneratedColumn() async throws {
        try await withLiveStorage { storage in
            let keys = (0..<3).map { _ in UUID() }
            for (i, key) in keys.enumerated() {
                _ = try await storage.rowStore.insert(table: "flagged", values: [
                    "id": .uuid(key), "flags": .bitmap(Int64(i)), "body": .text("body-\(i)"), "tag": .text("a"),
                ])
            }
            let seen = try await changes(on: storage, table: "flagged") {
                let updated = try await storage.rowStore.update(
                    table: "flagged", values: ["flags": .bitmap(0x23)],
                    where: .eq(Column(table: "flagged", name: "tag"), .text("a")))
                #expect(updated == 3)
            }
            let updates = seen.filter { $0.event == .update }
            #expect(updates.count == 3)
            #expect(Set(updates.compactMap(\.rowKey)) == Set(keys))
            #expect(updates.allSatisfy { $0.values?["low"] == .int(3) },
                    "each change carries the recomputed generated value; got \(updates.map { String(describing: $0.values?["low"]) })")
            for change in updates {
                let key = try #require(change.rowKey)
                let rows = try await stored(storage, "flagged", .eq(Column(table: "flagged", name: "id"), .uuid(key)))
                #expect(rows.count == 1)
                #expect(change.values == rows.first,
                        "\(key): the change must carry the post-update row \(String(describing: rows.first)); carried \(String(describing: change.values))")
            }
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresUndeclaredRowIdUpdateCarriesOnlyRowId() async throws {
        try await withLiveStorage { storage in
            let create = #"CREATE TABLE "undeclared_rows" ("row_id" UUID NOT NULL, "name" TEXT NOT NULL, "v" TEXT NOT NULL)"#
            let seed = #"INSERT INTO "undeclared_rows" ("row_id", "name", "v") VALUES ('11111111-1111-4111-8111-111111111111', 'a', 'x'), ('22222222-2222-4222-8222-222222222222', 'a', 'x')"#
            try await storage.executeFixtureSQL([create, seed])
            let r1 = try #require(UUID(uuidString: "11111111-1111-4111-8111-111111111111"))
            let r2 = try #require(UUID(uuidString: "22222222-2222-4222-8222-222222222222"))
            let seen = try await changes(on: storage, table: "undeclared_rows") {
                let updated = try await storage.rowStore.update(
                    table: "undeclared_rows", values: ["v": .text("z")],
                    where: .eq(Column(table: "undeclared_rows", name: "name"), .text("a")))
                #expect(updated == 2)
            }
            let updates = seen.filter { $0.event == .update }
            #expect(Set(updates.compactMap(\.rowKey)) == [r1, r2], "the changes are keyed by row_id")
            for change in updates {
                let key = try #require(change.rowKey)
                #expect(change.values == ["row_id": .uuid(key)],
                        "an undeclared table decodes no columns on read, so values is the key column only; carried \(String(describing: change.values))")
            }
        }
    }

    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresUpdateKeepsChangedColumnsNil() async throws {
        try await withLiveStorage { storage in
            let key = UUID()
            try await insertItem(storage.rowStore, key, body: "same", n: 1, tag: "a")
            let seen = try await changes(on: storage, table: "items") {
                _ = try await storage.rowStore.update(
                    table: "items", values: ["body": .text("same"), "n": .int(2)], where: idIs(key))
            }
            let updates = seen.filter { $0.event == .update }
            #expect(updates.map(\.rowKey) == [Optional(key)])
            #expect(updates.allSatisfy { $0.changedColumns == nil }, "PostgreSQL leaves changedColumns unknown")
            try await expectEachChangeCarriesItsRow(updates, storage)
        }
    }
}

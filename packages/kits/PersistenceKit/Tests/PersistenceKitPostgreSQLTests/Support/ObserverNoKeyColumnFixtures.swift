// ObserverNoKeyColumnFixtures.swift
//
// The no-key-column statements and round trips
// of PostgreSQLObserverTests (PostgreSQLObserverTests.swift).

@testable import PersistenceKitPostgreSQL
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLObserverTests {
    /// The predicate that selects the rows of `table` whose name is `name`.
    static func byName(_ table: String, _ name: String) -> StoragePredicate {
        .eq(Column(table: table, name: "name"), .text(name))
    }

    /// The no-key checks on `table`, run on `rows` (the pooled store, or a transaction's
    /// store): one UPDATE and one DELETE on the rows (a, 1) and (b, 2), then the stored
    /// contents. Errors propagate to the caller.
    func pgNoKeyColumnStatements(_ table: String, rows: any RowStore) async throws {
        let updated = try await rows.update(
            table: table, values: ["v": .text("9")], where: Self.byName(table, "a"))
        #expect(updated == 1, "\(table): UPDATE must report one affected row, got \(updated)")
        let deleted = try await rows.delete(table: table, where: Self.byName(table, "b"))
        #expect(deleted == 1, "\(table): DELETE must report one affected row, got \(deleted)")
        let remaining = try await rows.count(table: table, where: nil)
        #expect(remaining == 1, "\(table): one row must remain after the DELETE, got \(remaining)")
        let stored = try await rows.count(
            table: table, where: .eq(Column(table: table, name: "v"), .text("9")))
        #expect(stored == 1, "\(table): the UPDATE must have stored v = 9 on the surviving row")
    }

    /// One pooled-store round trip on `table`, then the observer check: a table with no
    /// key column carries no key to deliver, so nothing arrives. A thrown error is
    /// recorded against this table, so the other table still runs.
    func pgNoKeyColumnRoundTrip(_ table: String, storage: PostgreSQLStorage) async {
        let collected = storage.observer.observe(table: table, events: [.update, .delete])
        do {
            try await pgNoKeyColumnStatements(table, rows: storage.rowStore)
        } catch {
            Issue.record("\(table): \(error)")
        }
        let changes = await pgObserverAwait(collected, on: storage, table: table, event: .update)
        #expect(changes.isEmpty,
                "\(table): a table with no key column must record no change; the observer got \(changes.count)")
    }

    /// The transaction-block version of `pgNoKeyColumnRoundTrip`: the same statements run
    /// inside one transaction, which commits before the observer is read.
    func pgNoKeyColumnTransactionRoundTrip(_ table: String, storage: PostgreSQLStorage) async {
        let collected = storage.observer.observe(table: table, events: [.update, .delete])
        do {
            try await storage.transaction { txn in
                try await self.pgNoKeyColumnStatements(table, rows: txn.rowStore)
            }
        } catch {
            Issue.record("\(table): \(error)")
        }
        let changes = await pgObserverAwait(collected, on: storage, table: table, event: .update)
        #expect(changes.isEmpty,
                "\(table): a table with no key column must record no change after the transaction commits; the observer got \(changes.count)")
    }
}

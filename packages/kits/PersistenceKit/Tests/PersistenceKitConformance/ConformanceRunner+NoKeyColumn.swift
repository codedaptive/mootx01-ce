// ConformanceRunner+NoKeyColumn.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - No key column fixtures

    /// An UPDATE and a DELETE on a table with no key column must succeed, report
    /// their affected-row counts, and leave the stored rows as the statements set
    /// them. `no_key_declared` is in the opened schema with an empty primary key and
    /// no row_id column, on every backend. `no_key_undeclared` is created outside the
    /// opened schema, so it runs only where `supportsUndeclaredTables` is true.
    func noKeyColumnUpdateAndDeleteFixtures() async throws {
        let declared = TableDeclaration(
            name: "no_key_declared",
            columns: [.text("name"), .text("v")],
            primaryKey: []
        )
        let storage = try await factory()
        try await storage.open(schema: SchemaDeclaration(
            kitID: "ConformanceNoKeyKit", version: 1, tables: [declared]))
        defer { Task { await storage.close() } }

        for (name, value) in [("a", "1"), ("b", "2")] {
            _ = try await storage.rowStore.insert(
                table: "no_key_declared", values: ["name": .text(name), "v": .text(value)])
        }
        await assertNoKeyColumnRoundTrip(storage, table: "no_key_declared")

        guard supportsUndeclaredTables else { return }
        // Version 2 lists only `no_key_declared`, so the migration's table is undeclared.
        let create = #"CREATE TABLE "no_key_undeclared" ("name" TEXT NOT NULL, "v" TEXT NOT NULL)"#
        let seed = #"INSERT INTO "no_key_undeclared" ("name", "v") VALUES ('a', '1'), ('b', '2')"#
        try await migrate(storage, SchemaDeclaration(
            kitID: "ConformanceNoKeyKit", version: 2, tables: [declared],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .custom(sqlite: create, postgresql: create),
                .custom(sqlite: seed, postgresql: seed),
            ])]))
        await assertNoKeyColumnRoundTrip(storage, table: "no_key_undeclared")
    }

    /// One UPDATE and one DELETE on `table`, which holds the rows (a, 1) and (b, 2).
    /// Each count is checked by its own `#expect`, and the stored result is read
    /// back with a count, not a query: a query on an undeclared table has no
    /// declared columns to decode. A thrown failure is recorded per table so the
    /// declared fixture cannot prevent the undeclared fixture from running.
    private func assertNoKeyColumnRoundTrip(_ storage: any Storage, table: String) async {
        // The subscription is taken before the statements, so a change they produce is kept.
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.update, .delete]))
        func byName(_ name: String) -> StoragePredicate {
            .eq(Column(table: table, name: "name"), .text(name))
        }
        do {
            let updated = try await storage.rowStore.update(
                table: table, values: ["v": .text("9")], where: byName("a"))
            #expect(updated == 1, "\(backendName): UPDATE on \(table) must report one affected row, got \(updated)")
            let deleted = try await storage.rowStore.delete(table: table, where: byName("b"))
            #expect(deleted == 1, "\(backendName): DELETE on \(table) must report one affected row, got \(deleted)")
            let remaining = try await storage.rowStore.count(table: table, where: nil)
            #expect(remaining == 1, "\(backendName): one row must remain in \(table), got \(remaining)")
            let stored = try await storage.rowStore.count(
                table: table, where: .eq(Column(table: table, name: "v"), .text("9")))
            #expect(stored == 1, "\(backendName): the UPDATE must have stored v = 9 on the surviving row of \(table)")
        } catch {
            Issue.record("\(backendName): \(table): \(error)")
        }
        // A table with no key column carries no key to deliver, so the observer must
        // deliver nothing for either statement, on every backend.
        let recorded = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        #expect(recorded.isEmpty,
                "\(backendName): \(table) has no key column, so it must record no change; got \(recorded.count)")
    }
}

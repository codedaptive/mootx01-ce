// ConformanceRunner+RowKeyInserts.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    // MARK: - Row key fixtures (settled rule S-55, extends S-45; SPEC B-11)
    //
    // A row in a table with no key column, whose `row_id` decodes under the B-11 rule,
    // carries one change key on insert, upsert, update and delete: that `row_id`. The
    // fixtures in the ConformanceRunner+RowKey*.swift files check one vector each (V1 to V6), and one case each for the post-update
    // key, composite keys and upserts. They are not in runAll: each one runs as its own @Test
    // in every backend's suite, so a failure names its fixture.
    // Each vector has a declared table (`primaryKey: []`) and an undeclared one, created by
    // a migration. SQL backends exercise the undeclared shape; V1 and V6 assert
    // its invalidQuery refusal without a notification when unsupported.

    /// V1 and V2. One INSERT, UPDATE and DELETE per `row_id` form, on a declared table and on
    /// an undeclared one. Every change carries the `row_id` as its key.
    public func noKeyRowIdInsertUpdateDeleteShareOneKey(path: RowKeyFixturePath = .pooled) async throws {
        let key = try #require(UUID(uuidString: rowKeyFixtureRowID))
        // One table per form. The column type matches the form because PostgreSQL binds a
        // `.uuid` value as a native UUID, which a TEXT column refuses, and binds text as text.
        let forms: [(label: String, value: TypedValue, column: ColumnDeclaration, sqlType: String)] = [
            ("uuid", .uuid(key), .uuid("row_id"), "UUID"),
            ("lower", .text(rowKeyFixtureRowID), .text("row_id"), "TEXT"),
            ("upper", .text(rowKeyFixtureRowID.uppercased()), .text("row_id"), "TEXT"),
        ]
        let declared = forms.map { form in
            TableDeclaration(
                name: "rk_decl_\(form.label)", columns: [form.column, .text("name"), .text("v")], primaryKey: [])
        }
        let undeclaredCreates: [String] = supportsUndeclaredTables ? forms.map { form in
            #"CREATE TABLE "rk_undecl_\#(form.label)" ("row_id" \#(form.sqlType) NOT NULL, "name" TEXT NOT NULL, "v" TEXT NOT NULL)"#
        } : []
        let storage = try await openRowKeyStorage(declared: declared, undeclaredCreates: undeclaredCreates)
        defer { Task { await storage.close() } }
        for form in forms {
            await assertRowIDLifecycle(
                storage, table: "rk_decl_\(form.label)", rowID: form.value, expected: key, path: path)
            if supportsUndeclaredTables {
                await assertRowIDLifecycle(
                    storage, table: "rk_undecl_\(form.label)", rowID: form.value, expected: key, path: path)
            } else {
                await assertUndeclaredInsertRefused(
                    storage, table: "rk_undecl_\(form.label)", rowID: form.value, path: path)
            }
        }
    }

    /// V3. Two inserts with the same `row_id` into a table with no key succeed, because
    /// nothing makes `row_id` unique here. Both announce the `row_id` as their key, and the
    /// UPDATE and DELETE that match both rows each count two rows and emit two
    /// changes keyed by the `row_id`.
    public func noKeyDuplicateRowIdInsertsBothKeyedByRowId(path: RowKeyFixturePath = .pooled) async throws {
        let key = try #require(UUID(uuidString: rowKeyFixtureRowID))
        let table = "rk_dup"
        // No unique index on row_id: a unique index would make the second insert fail.
        let storage = try await openRowKeyStorage(declared: [
            TableDeclaration(name: table, columns: [.text("row_id"), .text("name"), .text("v")], primaryKey: []),
        ], undeclaredCreates: [])
        defer { Task { await storage.close() } }
        let byRowID = StoragePredicate.eq(Column(table: table, name: "row_id"), .text(rowKeyFixtureRowID))
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.insert, .update]))
        do {
            let (keys, updated) = try await withRowStore(storage, path) { rows in
                let first = try await rows.insert(table: table, values: [
                    "row_id": .text(rowKeyFixtureRowID), "name": .text("a"), "v": .text("1"),
                ])
                let second = try await rows.insert(table: table, values: [
                    "row_id": .text(rowKeyFixtureRowID), "name": .text("b"), "v": .text("1"),
                ])
                let affected = try await rows.update(table: table, values: ["v": .text("9")], where: byRowID)
                return ([first.key, second.key], affected)
            }
            #expect(keys == [key, key],
                    "\(backendName): both inserts into \(table) must return the row_id as their key, got \(keys)")
            #expect(updated == 2, "\(backendName): UPDATE on \(table) must report two affected rows, got \(updated)")
        } catch {
            Issue.record("\(backendName): \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        #expect(changes.map(\.event) == [.insert, .insert, .update, .update],
                "\(backendName): \(table) must record two inserts then two updates, got \(changes.map(\.event))")
        let expectedKeys: [RowKey?] = [key, key, key, key]
        #expect(changes.map(\.rowKey) == expectedKeys,
                "\(backendName): every change on \(table) must be keyed by the row_id, got \(changes.map(\.rowKey))")
        do {
            let remaining = try await storage.rowStore.count(table: table, where: nil)
            #expect(remaining == 2, "\(backendName): both duplicate rows must be stored in \(table), got \(remaining)")
        } catch {
            Issue.record("\(backendName): count on \(table): \(error)")
        }

        let (deletes, deleteReader) = collectChanges(storage.observer.observe(table: table, events: [.delete]))
        do {
            let deleted = try await withRowStore(storage, path) { rows in
                try await rows.delete(table: table, where: byRowID)
            }
            #expect(deleted == 2, "\(backendName): DELETE on \(table) must report two affected rows, got \(deleted)")
            let remaining = try await storage.rowStore.count(table: table, where: nil)
            #expect(remaining == 0, "\(backendName): both duplicate rows must be deleted from \(table), got \(remaining)")
        } catch {
            Issue.record("\(backendName): DELETE on \(table): \(error)")
        }
        let deleteChanges = await awaitChanges(deletes, storage: storage, table: table)
        deleteReader.cancel()
        #expect(deleteChanges.map(\.event) == [.delete, .delete],
                "\(backendName): \(table) must record two deletes, got \(deleteChanges.map(\.event))")
        let deleteKeys: [RowKey?] = [key, key]
        #expect(deleteChanges.map(\.rowKey) == deleteKeys,
                "\(backendName): both deletes on \(table) must be keyed by row_id, got \(deleteChanges.map(\.rowKey))")
    }
}

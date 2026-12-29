// ConformanceRunner+RowKeyUpserts.swift

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes

extension ConformanceRunner {
    /// An UPSERT whose written values carry no `row_id`, on a table with no key that already
    /// holds the row (matched on the unique `name`), keys its change and its RowHandle from the
    /// matched row's stored `row_id` (B-11, K-589). The upsert is a hit, so it updates the row.
    public func noKeyUpsertWithoutRowIdKeysFromStoredRowId(path: RowKeyFixturePath = .pooled) async throws {
        let key = try #require(UUID(uuidString: rowKeyFixtureRowID))
        let table = "rk_up_stored"
        let storage = try await openNameKeyedStorage(table: table)
        defer { Task { await storage.close() } }
        // Updates only: the insert's change is not part of this fixture.
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.update]))
        do {
            let handle = try await withRowStore(storage, path) { rows in
                _ = try await rows.insert(table: table, values: [
                    "row_id": .text(rowKeyFixtureRowID), "name": .text("n"), "v": .text("1"),
                ])
                return try await rows.upsert(
                    table: table, values: ["name": .text("n"), "v": .text("2")], conflictColumns: ["name"])
            }
            #expect(handle.key == key,
                    "\(backendName): the upsert on \(table) must return the stored row_id \(key) as key, got \(handle.key)")
        } catch {
            Issue.record("\(backendName): upsert on \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        #expect(changes.map(\.event) == [.update],
                "\(backendName): the upsert hit on \(table) must record one update, got \(changes.map(\.event))")
        let expectedKeys: [RowKey?] = [key]
        #expect(changes.map(\.rowKey) == expectedKeys,
                "\(backendName): the upsert on \(table) must be keyed by the stored row_id \(key), got \(changes.map(\.rowKey))")
    }

    /// An UPSERT that hits a row whose stored `row_id` does not decode records no change, and
    /// its RowHandle carries a freshly minted key, not the key the insert returned (B-11, S-76).
    /// The subscription covers updates only, so the insert's change is not counted.
    public func noKeyUpsertOverUndecodableStoredRowIdRecordsNoChange(path: RowKeyFixturePath = .pooled) async throws {
        let table = "rk_up_undec"
        let storage = try await openNameKeyedStorage(table: table)
        defer { Task { await storage.close() } }
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.update]))
        do {
            let (insertKey, upsertKey) = try await withRowStore(storage, path) { rows in
                let inserted = try await rows.insert(table: table, values: [
                    "row_id": .text("not-a-uuid"), "name": .text("n"), "v": .text("1"),
                ])
                let upserted = try await rows.upsert(
                    table: table, values: ["name": .text("n"), "v": .text("2")], conflictColumns: ["name"])
                return (inserted.key, upserted.key)
            }
            #expect(upsertKey != insertKey,
                    "\(backendName): the upsert over an undecodable row_id on \(table) must mint a fresh RowHandle key, got the insert's \(insertKey)")
        } catch {
            Issue.record("\(backendName): upsert on \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        #expect(changes.isEmpty,
                "\(backendName): the upsert over an undecodable row_id on \(table) must record no change, got \(changes.map(\.event))")
    }

    /// An UPSERT that writes an undecodable `row_id` (`garbage`) over a row whose stored `row_id`
    /// decodes to the fixture UUID keys its change and its RowHandle from that stored value, as
    /// it was before the write (B-11, K-589). The written text is not the key.
    public func noKeyUpsertWritingUndecodableRowIdKeysFromStoredRowId(path: RowKeyFixturePath = .pooled) async throws {
        let key = try #require(UUID(uuidString: rowKeyFixtureRowID))
        let table = "rk_up_write"
        let storage = try await openNameKeyedStorage(table: table)
        defer { Task { await storage.close() } }
        let (mailbox, reader) = collectChanges(storage.observer.observe(table: table, events: [.update]))
        do {
            let handle = try await withRowStore(storage, path) { rows in
                _ = try await rows.insert(table: table, values: [
                    "row_id": .text(rowKeyFixtureRowID), "name": .text("n"), "v": .text("1"),
                ])
                return try await rows.upsert(table: table, values: [
                    "row_id": .text("garbage"), "name": .text("n"), "v": .text("2"),
                ], conflictColumns: ["name"])
            }
            #expect(handle.key == key,
                    "\(backendName): the upsert on \(table) must return the stored row_id \(key) as key, got \(handle.key)")
        } catch {
            Issue.record("\(backendName): upsert on \(table): \(error)")
        }
        let changes = await awaitChanges(mailbox, storage: storage, table: table)
        reader.cancel()
        #expect(changes.map(\.event) == [.update],
                "\(backendName): the upsert hit on \(table) must record one update, got \(changes.map(\.event))")
        let expectedKeys: [RowKey?] = [key]
        #expect(changes.map(\.rowKey) == expectedKeys,
                "\(backendName): the upsert on \(table) must be keyed by the stored row_id \(key), got \(changes.map(\.rowKey))")
    }
}

// KeyIndexScanHarnessFixtures.swift
//
// The delete-equivalence harness of InMemoryKeyIndexTests: runs a delete on an
// indexable predicate and on its `.or` scan, and reads back what each left.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryKeyIndexTests {

    /// A delete's observable result, as multisets: the order of the delete
    /// notifications and of the rows is unspecified, and a duplicate keeps its
    /// multiplicity.
    struct DeleteOutcome: Sendable {
        let removed: Int
        let notices: [DeleteNotice: Int]
        let remaining: [[String: TypedValue]: Int]

        /// The number of delete notifications, counting duplicates.
        var noticeCount: Int { notices.values.reduce(0, +) }
        /// The number of rows left in the table, counting duplicates.
        var remainingCount: Int { remaining.values.reduce(0, +) }
    }

    /// A delete notification. Every row these cases delete has a key both
    /// stores derive alike (UUID, text, a single Int key by `integerRowKey`, a
    /// composite key by `compositeRowKey`, a keyless UUID row_id), so the
    /// indexed and scanned stores must announce the same keys.
    struct DeleteNotice: Hashable, Sendable {
        let table: String
        let event: StorageEvent
        let rowKey: RowKey?
        let values: [String: TypedValue]?
        let origin: ChangeOrigin
        let changedColumns: Set<String>?
    }

    private enum HarnessError: Error {
        /// The sentinel insert did not reach the observer.
        case sentinelNotDelivered
    }

    private func multiset<Element: Hashable>(_ items: [Element]) -> [Element: Int] {
        items.reduce(into: [:]) { $0[$1, default: 0] += 1 }
    }

    /// Builds a store with `table` and `rows`, observes its deletes and
    /// inserts, runs `predicate` as a delete, and reads back what it left.
    ///
    /// The sentinel insert ends the notification read. The observer yields
    /// each change before a write returns, so the sentinel's insert
    /// notification arrives after every notification the delete produced.
    private func deleteOutcome(
        _ predicate: StoragePredicate,
        table: TableDeclaration,
        rows: [[String: TypedValue]],
        sentinel: [String: TypedValue]
    ) async throws -> DeleteOutcome {
        let storage = makeStorage()
        try await openKit(storage, [table])
        for values in rows {
            _ = try await storage.rowStore.insert(table: table.name, values: values)
        }
        let stream = storage.observer.observe(table: table.name, events: [.delete, .insert])
        let deleted = try await storage.rowStore.delete(table: table.name, where: predicate)
        let remaining = try await storage.rowStore.query(table: table.name, where: nil)
        _ = try await storage.rowStore.insert(table: table.name, values: sentinel)
        guard let notices = await deleteNotices(from: stream) else {
            throw HarnessError.sentinelNotDelivered
        }
        return DeleteOutcome(
            removed: deleted,
            notices: multiset(notices),
            remaining: multiset(remaining.map(\.values))
        )
    }

    /// The delete notifications on `stream` in arrival order, up to the
    /// sentinel's insert. Nil if that insert does not arrive within the
    /// watchdog, which only a broken delivery path causes. A working path
    /// returns as soon as the sentinel is read.
    private func deleteNotices(from stream: AsyncStream<TableChange>) async -> [DeleteNotice]? {
        await withTaskGroup(of: [DeleteNotice]?.self) { group in
            group.addTask {
                var notices: [DeleteNotice] = []
                for await change in stream {
                    if change.event == .insert { return notices }
                    notices.append(DeleteNotice(
                        table: change.table,
                        event: change.event,
                        rowKey: change.rowKey,
                        values: change.values,
                        origin: change.origin,
                        changedColumns: change.changedColumns
                    ))
                }
                return nil
            }
            group.addTask {
                try? await Task.sleep(for: .seconds(10))
                return nil
            }
            let first = await group.next() ?? nil
            group.cancelAll()
            return first
        }
    }

    /// Runs `predicate` as a delete on one store, and `.or([predicate])` on an
    /// identical second store. The `.or` wrapper is answered from no key, so it
    /// is the scan that the indexable predicate must agree with.
    func indexedAndScanned(
        _ predicate: StoragePredicate,
        table: TableDeclaration,
        rows: [[String: TypedValue]],
        sentinel: [String: TypedValue]
    ) async throws -> (indexed: DeleteOutcome, scanned: DeleteOutcome) {
        let indexed = try await deleteOutcome(predicate, table: table, rows: rows, sentinel: sentinel)
        let scanned = try await deleteOutcome(.or([predicate]), table: table, rows: rows, sentinel: sentinel)
        return (indexed, scanned)
    }

    /// The indexable delete and the scan agree on the count, the notifications
    /// and the rows left behind.
    func expectSameOutcome(_ indexed: DeleteOutcome, _ scanned: DeleteOutcome) {
        #expect(indexed.removed == scanned.removed,
                "count: indexable delete \(indexed.removed), scan \(scanned.removed)")
        #expect(indexed.notices == scanned.notices, "delete notifications differ from the scan")
        #expect(indexed.remaining == scanned.remaining, "rows left behind differ from the scan")
    }

    /// The `kv` sentinel. Its id is outside every id the equivalence cases insert.
    func kvSentinel() -> [String: TypedValue] {
        kvRow("zz-sentinel", -1)
    }
}

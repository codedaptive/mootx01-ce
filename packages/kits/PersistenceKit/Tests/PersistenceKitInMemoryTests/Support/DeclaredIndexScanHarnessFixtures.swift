// DeclaredIndexScanHarnessFixtures.swift
//
// The scan-equivalence harness of InMemoryDeclaredIndexTests: the indexed shapes,
// and a write's outcome (count, notifications, rows left) on a fresh fixture store.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryDeclaredIndexTests {

    /// Every shape the index answers on the fixture. Each has a label for the
    /// failure message.
    var indexedShapes: [(String, StoragePredicate)] {
        [
            ("eq source", source("s1")),
            ("eq composite second column", .eq(col("b"), .text("b1"))),
            ("eq composite first column", .eq(col("a"), .text("a0"))),
            ("eq primary key", .eq(col("id"), .text("d4"))),
            ("in source", .in(col("source_id"), [.text("s1"), .text("s3")])),
            ("in empty", .in(col("source_id"), [])),
            ("literal", .literal(source("s2"))),
            ("and non-indexed first", .and([.eq(col("note"), .text("n1")), source("s1")])),
            ("nested and", .and([.and([.eq(col("note"), .text("n1")), .eq(col("a"), .text("a1"))])])),
            ("eq absent value", source("s9")),
        ]
    }

    /// A notification without ordering: compared as a multiset.
    struct Notice: Hashable, Sendable {
        let event: StorageEvent
        let rowKey: RowKey?
        let values: [String: TypedValue]?
        let changedColumns: Set<String>?
    }

    struct WriteOutcome: Equatable {
        let affected: Int
        let notices: [Notice: Int]
        let remaining: [[String: TypedValue]: Int]
    }

    private enum HarnessError: Error { case sentinelNotDelivered }

    /// Builds a fresh fixture store, runs `write` on it, and reads back the
    /// affected count, the update and delete notifications and the rows left.
    /// A sentinel insert ends the notification read: the observer yields each
    /// change before a write returns, so it arrives after the write's own.
    func writeOutcome(
        _ write: (InMemoryStorage) async throws -> Int
    ) async throws -> WriteOutcome {
        let storage = try await docsStore()
        let stream = storage.observer.observe(table: "docs", events: [.update, .delete, .insert])
        let affected = try await write(storage)
        let remaining = try await queried(storage, nil)
        _ = try await storage.rowStore.insert(table: "docs", values: ["id": .text("sentinel")])
        let notices: [Notice]? = await withTaskGroup(of: [Notice]?.self) { group in
            group.addTask {
                var seen: [Notice] = []
                for await change in stream {
                    if change.event == .insert { return seen }
                    seen.append(Notice(event: change.event, rowKey: change.rowKey,
                                       values: change.values, changedColumns: change.changedColumns))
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
        guard let notices else { throw HarnessError.sentinelNotDelivered }
        return WriteOutcome(affected: affected, notices: multiset(notices), remaining: remaining)
    }
}

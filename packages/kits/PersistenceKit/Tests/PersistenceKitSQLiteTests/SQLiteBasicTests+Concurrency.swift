// SQLiteBasicTests+Concurrency.swift
// SQLiteBasicTests: two concurrent transactions both commit.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitSQLite
import SQLCipher
import PersistenceKitTestSupport

extension SQLiteBasicTests {

    /// Two CONCURRENT transactions must both succeed: the second waits for the
    /// first instead of throwing transactionConflict. Background workers (reindex
    /// rollup, dream cycle, captures) legitimately overlap on one estate. True
    /// nesting (a block reentering its own backend) still fails loudly: see
    /// TransactionGateTests.
    @Test func concurrentTransactionsBothCommit() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: makeSchema())

        let (opened, signalOpened) = AsyncStream<Void>.makeStream()
        // The first transaction stays open until the second is parked on its gate.
        @Sendable func insert(_ tag: String, holdForWaiter: Bool) async throws {
            defer { if holdForWaiter { signalOpened.finish() } }
            try await storage.transaction { txn in
                _ = try await txn.rowStore.insert(
                    table: "drawers",
                    values: [
                        "row_id": .uuid(UUID()),
                        "adjective": .bitmap(0),
                        "operational": .bitmap(0),
                        "provenance": .bitmap(0),
                        "verbatim": .text(tag),
                        "captured_at": .timestamp(Date())
                    ]
                )
                if holdForWaiter {
                    signalOpened.yield(())
                    signalOpened.finish()
                    let deadline = ContinuousClock.now + .seconds(10)
                    while await storage.gateWaiterCount() == 0 {
                        if ContinuousClock.now >= deadline {
                            Issue.record("the second transaction did not park on the gate")
                            break
                        }
                        await Task.yield()
                    }
                }
            }
        }

        try await withThrowingTaskGroup(of: Void.self) { group in
            group.addTask { try await insert("first", holdForWaiter: true) }
            group.addTask {
                for await _ in opened { break }
                try await insert("second", holdForWaiter: false)
            }
            try await group.waitForAll()
        }

        let count = try await storage.rowStore.count(table: "drawers", where: nil)
        #expect(count == 2, "both concurrent transactions must commit")
        await storage.close()
    }
}

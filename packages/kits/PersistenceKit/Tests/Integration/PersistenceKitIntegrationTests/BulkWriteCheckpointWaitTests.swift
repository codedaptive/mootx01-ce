// BulkWriteCheckpointWaitTests.swift
//
// `Storage.withBulkWrites` on SQLite: the truncating checkpoint that closes the
// outermost bracket waits for another task's open transaction instead of
// running under it or failing, then truncates the log and leaves that
// transaction's row committed. It opens a real SQLite file and drives WAL
// concurrency between two tasks, so it is an integration test. The rest of the
// bulk-write contract is in Tests/PersistenceKitSQLiteTests/BulkWriteTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite

@Suite("Bulk-write exit checkpoint wait", .serialized, .persistenceScratchDirectory)
struct BulkWriteCheckpointWaitTests {

    private actor Completion {
        private(set) var finished = false
        func finish() { finished = true }
    }

    private func makeStorage() throws -> (SQLiteStorage, URL) {
        let dir = try PersistenceScratchDirectory.directory("pk-bulkwrite")
        let dbURL = dir.appendingPathComponent("estate.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dbURL, busyTimeout: 5.0)))
        return (storage, dbURL)
    }

    private var schema: SchemaDeclaration {
        SchemaDeclaration(
            kitID: "BulkWriteTestKit",
            version: 1,
            tables: [TableDeclaration(
                name: "bulk",
                columns: [.text("row_id"), .text("payload")],
                primaryKey: ["row_id"])])
    }

    private func walBytes(_ dbURL: URL) -> Int64 {
        ((try? FileManager.default.attributesOfItem(atPath: dbURL.path + "-wal")[.size]) as? Int64) ?? 0
    }

    @Test func bulkExitCheckpointWaitsForAnotherTasksOpenTransaction() async throws {
        let (storage, url) = try makeStorage()
        try await storage.open(schema: schema)
        let (entered, enteredSignal) = AsyncStream<Void>.makeStream()
        let (release, releaseSignal) = AsyncStream<Void>.makeStream()
        let completion = Completion()

        let a = Task {
            defer { enteredSignal.finish() }
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.insert(
                    table: "bulk", values: ["row_id": .text("a"), "payload": .text("committed")])
                enteredSignal.yield(())
                var iterator = release.makeAsyncIterator()
                _ = await iterator.next()
            }
        }
        var enteredIterator = entered.makeAsyncIterator()
        guard await enteredIterator.next() != nil else {
            try await a.value
            Issue.record("transaction ended before inserting its row")
            return
        }
        let b = Task { () -> Result<Void, any Error> in
            let result: Result<Void, any Error>
            do {
                try await storage.withBulkWrites { }
                result = .success(())
            } catch {
                result = .failure(error)
            }
            await completion.finish()
            return result
        }
        while true {
            if await storage.waitingWriteCount() == 1 { break }
            if await completion.finished { break }
            await Task.yield()
        }
        let finishedWhileTransactionOpen = await completion.finished
        releaseSignal.yield(())
        releaseSignal.finish()
        try await a.value
        let result = await b.value
        let errorText: String
        switch result {
        case .success: errorText = "none"
        case .failure(let error): errorText = String(describing: error)
        }
        #expect(!finishedWhileTransactionOpen, "checkpoint must wait for the transaction; B error: \(errorText)")
        if case .failure = result {
            Issue.record("bulk bracket must return normally; B error: \(errorText)")
        }
        #expect(await storage.bulkWriteCheckpointCount() == 1, "B error: \(errorText)")
        #expect(walBytes(url) == 0, "B error: \(errorText)")
        let rows = try await storage.rowStore.query(table: "bulk", where: nil, orderBy: [], limit: nil, offset: nil)
        #expect(rows.first?["payload"] == .text("committed"), "B error: \(errorText)")
    }
}

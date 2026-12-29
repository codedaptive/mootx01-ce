// BulkWriteTests.swift
//
// `Storage.withBulkWrites` contract on the SQLite backend: the automatic WAL
// checkpoint is raised to a bound for the bracket (an enclosing deferred
// bracket's, else `bulkWriteWALPages`), so a long pass keeps the log within the
// bound plus one transaction; ONE truncating checkpoint runs when the outermost
// bracket closes, brackets nest, and a failing body still restores the
// threshold. Backends without a WAL run the body unchanged.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite

@Suite("Bulk-write bracket", .serialized, .persistenceScratchDirectory)
struct BulkWriteTests {

    private struct Boom: Error {}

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

    /// Commit `transactions` transactions of `rows` 4 KB rows each.
    private func writeCommits(_ storage: SQLiteStorage, transactions: Int, rows: Int, tag: String) async throws {
        let blob = String(repeating: "x", count: 4096)
        for t in 0..<transactions {
            try await storage.transaction(isolation: .serializable) { txn in
                for r in 0..<rows {
                    _ = try await txn.rowStore.insert(
                        table: "bulk",
                        values: ["row_id": .text("\(tag)-\(t)-\(r)"), "payload": .text(blob)])
                }
            }
        }
    }

    @Test func commitsInsideTheBracketCheckpointAtTheBulkBoundAndOneCheckpointEndsIt() async throws {
        let (storage, url) = try makeStorage()
        try await storage.open(schema: schema)
        let threshold = Int64(SQLiteConnection.walAutocheckpointPages) * 4096
        #expect(try await storage.walAutocheckpointPages() == Int64(SQLiteConnection.walAutocheckpointPages))

        // 40 commits x 100 rows x 4 KB = ~16 MB of WAL, four times the default
        // auto-checkpoint threshold and under the bulk bound: without the
        // bracket the log would have been checkpointed several times along the
        // way.
        let insideWal = try await storage.withBulkWrites { () -> Int64 in
            try await writeCommits(storage, transactions: 40, rows: 100, tag: "a")
            #expect(try await storage.walAutocheckpointPages() == Int64(SQLiteConnection.bulkWriteWALPages))
            return walBytes(url)
        }
        #expect(insideWal > 3 * threshold, "the log grew past the default threshold through 40 commits")
        #expect(await storage.bulkWriteCheckpointCount() == 1, "exactly one checkpoint, at the end")
        #expect(walBytes(url) == 0, "the end-of-pass checkpoint truncated the log")
        #expect(try await storage.walAutocheckpointPages() == Int64(SQLiteConnection.walAutocheckpointPages))
        let count = try await storage.rowStore.count(table: "bulk", where: nil)
        #expect(count == 40 * 100)
    }

    @Test func nestedBracketsCheckpointOnceAtTheOutermostEdge() async throws {
        let (storage, _) = try makeStorage()
        try await storage.open(schema: schema)
        try await storage.withBulkWrites {
            try await storage.withBulkWrites {
                try await writeCommits(storage, transactions: 2, rows: 5, tag: "n")
            }
            // The inner bracket closing leaves the bulk bound in place.
            #expect(try await storage.walAutocheckpointPages() == Int64(SQLiteConnection.bulkWriteWALPages))
            #expect(await storage.bulkWriteCheckpointCount() == 0)
        }
        #expect(await storage.bulkWriteCheckpointCount() == 1)
        #expect(try await storage.walAutocheckpointPages() == Int64(SQLiteConnection.walAutocheckpointPages))
    }

    @Test func aFailingBodyStillRestoresThePolicyAndKeepsItsOwnError() async throws {
        let (storage, _) = try makeStorage()
        try await storage.open(schema: schema)
        await #expect(throws: Boom.self) {
            try await storage.withBulkWrites { () -> Void in
                try await writeCommits(storage, transactions: 2, rows: 5, tag: "f")
                throw Boom()
            }
        }
        #expect(try await storage.walAutocheckpointPages() == Int64(SQLiteConnection.walAutocheckpointPages))
        #expect(await storage.bulkWriteCheckpointCount() == 1)
        // Committed work survives the failure, as it does without the bracket.
        #expect(try await storage.rowStore.count(table: "bulk", where: nil) == 10)
        // The failed bracket closed: a later one opens at the bulk bound, writes,
        // and ends with its own checkpoint.
        try await storage.withBulkWrites {
            try await writeCommits(storage, transactions: 1, rows: 5, tag: "g")
            #expect(try await storage.walAutocheckpointPages() == Int64(SQLiteConnection.bulkWriteWALPages))
        }
        #expect(await storage.bulkWriteCheckpointCount() == 2)
        #expect(try await storage.walAutocheckpointPages() == Int64(SQLiteConnection.walAutocheckpointPages))
        #expect(try await storage.rowStore.count(table: "bulk", where: nil) == 15)
    }

    /// A bulk pass that writes four times its bound never lets the log file
    /// past the bound plus one transaction: SQLite checkpoints at the bound
    /// and the next commit restarts the log. The bound here is an enclosing
    /// deferred bracket's 1000 pages (4 MB), so the pass stays small; the bulk
    /// bound alone (`bulkWriteWALPages`) behaves the same at 128 MB.
    @Test func aLongBulkPassKeepsTheLogWithinItsBound() async throws {
        let (storage, url) = try makeStorage()
        try await storage.open(schema: schema)
        let bound = Int64(SQLiteConnection.walAutocheckpointPages) * 4096
        let blob = String(repeating: "x", count: 4096)
        let peak = try await storage.withDeferredCheckpoints(walPages: SQLiteConnection.walAutocheckpointPages) {
            try await storage.withBulkWrites { () -> Int64 in
                var peak: Int64 = 0
                // 40 commits of ~400 KB: ~16 MB through a 4 MB bound.
                for t in 0..<40 {
                    try await storage.transaction(isolation: .serializable) { txn in
                        for r in 0..<100 {
                            _ = try await txn.rowStore.insert(
                                table: "bulk", values: ["row_id": .text("l-\(t)-\(r)"), "payload": .text(blob)])
                        }
                    }
                    peak = max(peak, walBytes(url))
                }
                return peak
            }
        }
        #expect(peak > bound / 2, "the pass wrote enough to reach the bound: \(peak) bytes")
        #expect(peak < bound + 2 * 1024 * 1024, "the log stayed within the bound plus one transaction: \(peak) bytes")
        #expect(walBytes(url) == 0, "the end-of-pass checkpoint truncated the log")
        #expect(try await storage.rowStore.count(table: "bulk", where: nil) == 40 * 100)
    }

    @Test func inMemoryBackendRunsTheBodyUnchanged() async throws {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        let value = try await storage.withBulkWrites { 42 }
        #expect(value == 42)
    }

    // MARK: - Deferred-checkpoint bracket (`Storage.withDeferredCheckpoints`)

    @Test func deferredBracketRaisesTheThresholdAndRestoresIt() async throws {
        let (storage, _) = try makeStorage()
        try await storage.open(schema: schema)
        #expect(try await storage.walAutocheckpointPages() == 1000)
        try await storage.withDeferredCheckpoints(walPages: 32_768) {
            let outer = try await storage.walAutocheckpointPages()
            #expect(outer == 32_768)
            // Nested: the outermost bracket's threshold holds.
            try await storage.withDeferredCheckpoints(walPages: 5_000) {
                let nested = try await storage.walAutocheckpointPages()
                #expect(nested == 32_768)
            }
            // A bulk-write bracket opened inside takes the deferred bound, and
            // hands the deferred threshold back when it closes.
            try await storage.withBulkWrites {
                let bulk = try await storage.walAutocheckpointPages()
                #expect(bulk == 32_768)
            }
            let after = try await storage.walAutocheckpointPages()
            #expect(after == 32_768)
        }
        #expect(try await storage.walAutocheckpointPages() == 1000)
        // A failing body still restores the default.
        await #expect(throws: Boom.self) {
            try await storage.withDeferredCheckpoints(walPages: 32_768) { throw Boom() }
        }
        #expect(try await storage.walAutocheckpointPages() == 1000)
        // A threshold below the default never lowers it.
        try await storage.withDeferredCheckpoints(walPages: 10) {
            let low = try await storage.walAutocheckpointPages()
            #expect(low == 1000)
        }
    }

    @Test func deferredCommitsStayReadableAndTheWALStaysBounded() async throws {
        let (storage, url) = try makeStorage()
        try await storage.open(schema: schema)
        try await storage.withDeferredCheckpoints(walPages: 2_000) {
            try await writeCommits(storage, transactions: 40, rows: 25, tag: "d")
            // Another connection reads every committed row while the bracket is open.
            let reader = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(),
                backend: .sqlite(url: url, busyTimeout: 5.0)))
            try await reader.open(schema: schema)
            let rows = try await reader.rowStore.count(table: "bulk", where: nil)
            #expect(rows == 1_000)
            await reader.close()
        }
        // 1,000 4 KB rows is about 2,000 pages: past the 2,000-page bound the
        // automatic checkpoint ran inside the bracket, so the WAL never held the
        // whole run (a WAL frame is 4 KB plus a 24-byte header).
        #expect(walBytes(url) < Int64(2_600 * (4096 + 24)), "WAL \(walBytes(url)) bytes")
    }

}

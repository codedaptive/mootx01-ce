import PersistenceKitSchemaMigrations
// withIndicesDropped nested in and around the checkpoint brackets and itself,
// and a window waiting behind a foreign transaction.

import Foundation
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite
import SQLite3
import Testing

@Suite("With indices dropped: nesting and concurrency", .persistenceScratchDirectory)
struct WithIndicesDroppedNestingTests: WithIndicesDroppedFixture {
    @Test func aWindowWaitingOnAForeignTransactionValidatesAfterItsRollback() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.v1)
        let ready = Signal(), release = Signal()
        let transaction = Task.detached {
            try await storage.transaction { _ in
                try await migrateSchema(of: storage, to: Self.v2, admission: mintSchemaUpgradeAdmission())
                await ready.send()
                await release.wait()
                throw BlockFailure.sample
            }
        }
        await ready.wait()
        let flag = Flag()
        let window = Task.detached {
            try await storage.withIndicesDropped(["X"]) { await flag.set() }
        }
        // The window must be parked at the gate, behind the transaction that
        // declared X, before the rollback: a window that checked its names
        // before the gate would find X declared and drop it.
        var polls = 0
        while await storage.backend.waitingWriteCount() == 0, polls < 100_000 {
            polls += 1
            await Task.yield()
        }
        #expect(await storage.backend.waitingWriteCount() == 1)
        await release.send()
        do {
            try await transaction.value
            Issue.record("expected rollback")
        } catch BlockFailure.sample {}
        do {
            try await window.value
            Issue.record("expected invalidQuery after rollback")
        } catch let error as StorageError {
            #expect(error == .invalidQuery(detail: "withIndicesDropped: index \"X\" is not declared on this storage"))
        }
        #expect(await !flag.ran)
        #expect(try Self.indexSQL("X", at: url).isEmpty)
        await storage.close()
    }

    @Test func nestsWithBulkWritesEitherWay() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        try await storage.withBulkWrites {
            try await storage.withIndicesDropped(["A"]) { () async throws in
                #expect(try Self.indexSQL("A", at: url).isEmpty)
            }
            #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        }
        try await storage.withIndicesDropped(["A"]) {
            try await storage.withBulkWrites { () async throws in
                #expect(try Self.indexSQL("A", at: url).isEmpty)
            }
            #expect(try Self.indexSQL("A", at: url).isEmpty)
        }
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        await storage.close()
    }

    @Test func nestsWithDeferredCheckpointsEitherWay() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        let first = try await storage.withDeferredCheckpoints(walPages: 100) {
            try await storage.withIndicesDropped(["A"]) { () async throws -> Int in
                #expect(try Self.indexSQL("A", at: url).isEmpty)
                return 42
            }
        }
        #expect(first == 42)
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        let second = try await storage.withIndicesDropped(["A"]) {
            try await storage.withDeferredCheckpoints(walPages: 100) { () async throws -> Int in
                #expect(try Self.indexSQL("A", at: url).isEmpty)
                return 43
            }
        }
        #expect(second == 43)
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        await storage.close()
    }

    @Test func nestedWindowsKeepAnOuterNameDropped() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        try await storage.withIndicesDropped(["A"]) {
            try await storage.withIndicesDropped(["A", "B"]) { () async throws in
                #expect(try Self.indexSQL("A", at: url).isEmpty)
                #expect(try Self.indexSQL("B", at: url).isEmpty)
            }
            #expect(try Self.indexSQL("A", at: url).isEmpty)
            #expect(try Self.indexSQL("B", at: url) == ["CREATE INDEX \"B\" ON \"items\" (\"id\")"])
        }
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        await storage.close()
    }
}

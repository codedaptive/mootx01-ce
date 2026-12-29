import PersistenceKitSchemaMigrations
// The withIndicesDropped refusals (undeclared, UNIQUE, not activated) and the
// basic window: dropped inside the block, recreated after it succeeds or fails.

import Foundation
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite
import SQLite3
import Testing

@Suite("With indices dropped: refusals and the window", .persistenceScratchDirectory)
struct WithIndicesDroppedRefusalTests: WithIndicesDroppedFixture {
    @Test func refusesAnUndeclaredNameBeforeDroppingAnything() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        let flag = Flag()
        do {
            try await storage.withIndicesDropped(["A", "nope"]) { await flag.set() }
            Issue.record("expected invalidQuery")
        } catch let error as StorageError {
            #expect(error == .invalidQuery(detail: "withIndicesDropped: index \"nope\" is not declared on this storage"))
        }
        #expect(await !flag.ran)
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        await storage.close()
    }

    @Test func refusesAUniqueIndexBeforeDroppingAnything() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        let flag = Flag()
        do {
            try await storage.withIndicesDropped(["A", "U"]) { await flag.set() }
            Issue.record("expected invalidQuery")
        } catch let error as StorageError {
            #expect(error == .invalidQuery(detail: "withIndicesDropped: index \"U\" is UNIQUE; dropping it would let duplicates in"))
        }
        #expect(await !flag.ran)
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        #expect(try Self.indexSQL("U", at: url) == ["CREATE UNIQUE INDEX \"U\" ON \"items\" (\"id\")"])
        await storage.close()
    }

    @Test func anAdmittedStorageDoesNotHealUntilActivated() async throws {
        let (first, url) = try Self.makeStorage()
        try await first.open(schema: Self.schema)
        await first.close()
        try Self.execute("DROP INDEX A", at: url)
        let admitted = try #require(try SQLiteStorage.admit(configuration: Self.configuration(url)))
        let flag = Flag()
        do {
            try await admitted.withIndicesDropped(["A"]) { await flag.set() }
            Issue.record("expected not-activated refusal")
        } catch StorageError.backendError(let detail) {
            #expect(detail == "admitted storage is not activated; call activate() before withIndicesDropped")
        } catch {
            Issue.record("expected backendError, got \(error)")
        }
        #expect(await !flag.ran)
        #expect(try Self.indexSQL("A", at: url).isEmpty)
        try await admitted.activate()
        #expect(try Self.indexSQL("A", at: url).isEmpty)
        try await migrateSchema(of: admitted, to: Self.schemaV2, admission: mintSchemaUpgradeAdmission())
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        await admitted.close()
    }

    @Test func dropsTheNamedIndexOnlyInsideTheBlock() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        try await storage.withIndicesDropped(["A"]) { () async throws in
            #expect(try Self.indexSQL("A", at: url).isEmpty)
            #expect(try Self.indexSQL("B", at: url) == ["CREATE INDEX \"B\" ON \"items\" (\"id\")"])
            #expect(try Self.indexSQL("U", at: url) == ["CREATE UNIQUE INDEX \"U\" ON \"items\" (\"id\")"])
        }
        await storage.close()
    }

    @Test func recreatesTheIndexAfterTheBlockSucceeds() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        let result = try await storage.withIndicesDropped(["A"]) {
            _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("one"), "value": .text("payload")])
            return 42
        }
        #expect(result == 42)
        #expect(try await storage.rowStore.count(table: "items", where: nil) == 1)
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        await storage.close()
    }

    @Test func recreatesTheIndexAndReturnsTheBlocksErrorWhenTheBlockFails() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        do {
            try await storage.withIndicesDropped(["A"]) { throw BlockFailure.sample }
            Issue.record("expected block error")
        } catch BlockFailure.sample {
        } catch {
            Issue.record("expected block error, got \(error)")
        }
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        await storage.close()
    }
}

import PersistenceKitSchemaMigrations
// withIndicesDropped drop and recreate failures, and the DEBUG seams that
// inject them (disk full, a failed window statement).

import Foundation
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite
import SQLite3
import Testing

@Suite("With indices dropped: failures", .persistenceScratchDirectory)
struct WithIndicesDroppedFailureTests: WithIndicesDroppedFixture {
    @Test func aDeclaredIndexWhoseTableALaterMigrationDroppedReportsTheRecreateFailure() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        let v2 = SchemaDeclaration(kitID: "WithIndicesDropped", version: 2, tables: [],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "items")])])
        try await migrateSchema(of: storage, to: v2, admission: mintSchemaUpgradeAdmission())
        let flag = Flag()
        do {
            try await storage.withIndicesDropped(["A"]) { await flag.set() }
            Issue.record("expected recreate failure")
        } catch StorageError.backendError(let detail) {
            #expect(detail == "withIndicesDropped: recreate index \"A\" failed: no such table: main.items")
        } catch {
            Issue.record("expected backendError, got \(error)")
        }
        #expect(await flag.ran)
        #expect(try Self.indexSQL("A", at: url).isEmpty)
        await storage.close()
    }

    @Test func aCreateThatCannotBeBuiltReportsItsOwnError() async throws {
        let (first, url) = try Self.makeStorage()
        try await first.open(schema: Self.v1)
        await first.close()
        let floatPartial = SchemaDeclaration(kitID: "RollbackIndices", version: 1, tables: [Self.table],
            indices: [IndexDeclaration(name: "F", table: "items", columns: ["value"], predicate: .eq(Column(table: "items", name: "id"), .float(1.5)))])
        let storage = try SQLiteStorage(configuration: Self.configuration(url))
        try await storage.openExisting(schema: floatPartial)
        do {
            try await storage.withIndicesDropped(["F"]) { }
            Issue.record("expected recreate failure")
        } catch StorageError.backendError(let detail) {
            #expect(detail == "withIndicesDropped: recreate index \"F\" failed: invalid query: a literal predicate value must be an integer or text")
        } catch {
            Issue.record("expected backendError, got \(error)")
        }
        await storage.close()
    }

    @Test func reportsARecreateFailure() async throws {
        for blockFails in [false, true] {
            let (storage, url) = try Self.makeStorage()
            try await storage.open(schema: Self.schema)
            do {
                try await storage.withIndicesDropped(["A"]) {
                    try Self.execute("CREATE TABLE A (id TEXT)", at: url)
                    if blockFails { throw BlockFailure.sample }
                }
                Issue.record("expected recreate failure")
            } catch StorageError.backendError(let detail) {
                let expected = "withIndicesDropped: recreate index \"A\" failed: there is already a table named A"
                #expect(detail == expected + (blockFails ? "; the block failed first: sample" : ""))
            } catch {
                Issue.record("expected backendError, got \(error)")
            }
            await storage.close()
        }
    }

    #if DEBUG
    @Test func countOnlyWindowStepsRefuseInAnEndedTransaction() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        try await storage.withIndicesDropped(["A"]) {
            do {
                try await storage.transaction { txn in
                    do {
                        try await storage.withIndicesDropped(["A"]) {
                            await storage.backend.injectDiskFull(atWrite: 1)
                            do {
                                _ = try await txn.rowStore.insert(table: "items", values: ["id": .text("x"), "value": .text("v")])
                                Issue.record("expected disk-full failure")
                            } catch StorageError.transactionEnded {}
                            do {
                                try await storage.withIndicesDropped(["A"]) { Issue.record("nested body must not run") }
                                Issue.record("expected count-only open refusal")
                            } catch StorageError.backendError(let detail) {
                                #expect(detail == "withIndicesDropped: drop index \"A\" failed: write refused: the transaction ended underneath its block after a failed statement")
                            }
                        }
                        Issue.record("expected count-only close refusal")
                    } catch StorageError.backendError(let detail) {
                        #expect(detail == "withIndicesDropped: recreate index \"A\" failed: write refused: the transaction ended underneath its block after a failed statement")
                    }
                }
                Issue.record("expected transaction-ended refusal")
            } catch StorageError.transactionEnded {}
            #expect(try Self.indexSQL("A", at: url).isEmpty)
        }
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        await storage.close()
    }
    #endif

    #if DEBUG
    @Test func aDropThatEndsTheTransactionReportsSQLitesMessage() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        do {
            try await storage.transaction { txn in
                await storage.backend.injectIndexWindowStatementFailure()
                do {
                    try await storage.withIndicesDropped(["A"]) { Issue.record("body must not run") }
                    Issue.record("expected drop failure")
                } catch StorageError.backendError(let detail) {
                    #expect(detail == "withIndicesDropped: drop index \"A\" failed: no such table: injected_window_statement_failure")
                }
                #expect(await storage.backend.indexWindowCounts["A"] == nil)
                do {
                    _ = try await txn.rowStore.insert(table: "items", values: ["id": .text("x"), "value": .text("v")])
                    Issue.record("expected the write to refuse")
                } catch StorageError.transactionEnded {}
            }
            Issue.record("expected the commit to refuse")
        } catch StorageError.transactionEnded {}
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        #expect(try await storage.rowStore.count(table: "items", where: nil) == 0)
        await storage.close()
    }

    @Test func aCreateThatEndsTheTransactionReportsSQLitesMessage() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        do {
            try await storage.transaction { txn in
                do {
                    try await storage.withIndicesDropped(["A"]) {
                        #expect(await storage.backend.indexWindowCounts["A"] == 1)
                        await storage.backend.injectIndexWindowStatementFailure()
                    }
                    Issue.record("expected recreate failure")
                } catch StorageError.backendError(let detail) {
                    #expect(detail == "withIndicesDropped: recreate index \"A\" failed: no such table: injected_window_statement_failure")
                }
                #expect(await storage.backend.indexWindowCounts["A"] == nil)
                do {
                    _ = try await txn.rowStore.insert(table: "items", values: ["id": .text("x"), "value": .text("v")])
                    Issue.record("expected the write to refuse")
                } catch StorageError.transactionEnded {}
            }
            Issue.record("expected the commit to refuse")
        } catch StorageError.transactionEnded {}
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        #expect(try await storage.rowStore.count(table: "items", where: nil) == 0)
        await storage.close()
    }
    #endif

    #if DEBUG
    @Test func aFailedDropRecreatesTheNamesAlreadyDroppedAndSkipsTheBlock() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.schema)
        let flag = Flag()
        await storage.backend.injectDiskFull(atWrite: 2)
        do {
            try await storage.withIndicesDropped(["A", "B"]) { await flag.set() }
            Issue.record("expected drop failure")
        } catch StorageError.backendError(let detail) {
            #expect(detail == "withIndicesDropped: drop index \"B\" failed: step: database or disk is full (SQLITE_FULL, injected)")
        } catch {
            Issue.record("expected backendError, got \(error)")
        }
        #expect(await !flag.ran)
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        #expect(try Self.indexSQL("B", at: url) == ["CREATE INDEX \"B\" ON \"items\" (\"id\")"])
        await storage.close()
    }
    #endif
}

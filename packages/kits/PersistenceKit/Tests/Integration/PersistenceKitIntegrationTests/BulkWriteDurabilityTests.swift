// BulkWriteDurabilityTests.swift
//
// Bulk-write durability follows the outermost bracket and is restored on exit,
// including when the body throws. This is an integration test because it opens
// a real SQLite file and reads the write connection's synchronous level.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite

@Suite("Bulk-write durability", .serialized, .persistenceScratchDirectory)
struct BulkWriteDurabilityTests {
    enum Case: String, CaseIterable {
        case defaultBracket, relaxed, bodyThrows, relaxedOuter, durableOuter
    }

    enum BodyFailure: Error, Equatable { case sample }

    enum RestoreFailureCase: String, CaseIterable {
        case plainWrite, transaction, bodyFailure
    }

    @Test(arguments: Case.allCases)
    func bulkWriteDurability(testCase: Case) async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-bulk-durability")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "BulkDurability", version: 1,
            tables: [TableDeclaration(name: "items", columns: [.text("id")], primaryKey: ["id"])]))

        switch testCase {
        case .defaultBracket:
            let inside = try await storage.withBulkWrites {
                try await storage.synchronousLevel()
            }
            #expect(inside == 1)
        case .relaxed:
            let inside = try await storage.withBulkWrites(options: .relaxedDurability) {
                try await storage.synchronousLevel()
            }
            #expect(inside == 0)
        case .bodyThrows:
            do {
                try await storage.withBulkWrites(options: .relaxedDurability) {
                    throw BodyFailure.sample
                }
                Issue.record("Expected the body's error")
            } catch let error as BodyFailure {
                #expect(error == .sample)
            } catch {
                Issue.record("Expected the body's error, got \(error)")
            }
        case .relaxedOuter:
            let levels = try await storage.withBulkWrites(options: .relaxedDurability) {
                let inside = try await storage.withBulkWrites(options: .durable) {
                    try await storage.synchronousLevel()
                }
                return [inside, try await storage.synchronousLevel()]
            }
            #expect(levels == [0, 0])
        case .durableOuter:
            let inside = try await storage.withBulkWrites(options: .durable) {
                try await storage.withBulkWrites(options: .relaxedDurability) {
                    try await storage.synchronousLevel()
                }
            }
            #expect(inside == 1)
        }
        #expect(try await storage.synchronousLevel() == 1)
        await storage.close()
    }

    @Test(arguments: RestoreFailureCase.allCases)
    func aFailedRestoreRefusesWritesUntilItsRetrySucceeds(testCase: RestoreFailureCase) async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-bulk-restore-failure")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "BulkDurability", version: 1,
            tables: [TableDeclaration(name: "items", columns: [.text("id")], primaryKey: ["id"])]))
        let checkpointsBefore = await storage.bulkWriteCheckpointCount()
        await storage.failNextSynchronousRestores(testCase == .bodyFailure ? 1 : 2)

        do {
            try await storage.withBulkWrites(options: .relaxedDurability) {
                if testCase == .bodyFailure {
                    throw StorageError.backendError(underlying: "body marker")
                }
            }
            Issue.record("Expected a synchronous restore error")
        } catch StorageError.backendError(let underlying) {
            #expect(underlying.contains("synchronous restore"))
            if testCase == .bodyFailure {
                #expect(underlying.contains("body marker"))
            }
        } catch {
            Issue.record("Expected a backend error, got \(error)")
        }
        #expect(await storage.bulkWriteCheckpointCount() - checkpointsBefore == 0)
        #expect(try await storage.synchronousLevel() == 0)
        #expect(try await storage.rowStore.count(table: "items", where: nil) == 0)

        let blockRan = IndicesDroppedFlag()
        if testCase != .bodyFailure {
            do {
                if testCase == .transaction {
                    try await storage.transaction(isolation: .serializable) { txn in
                        await blockRan.set()
                        _ = try await txn.rowStore.insert(table: "items", values: ["id": .text("refused")])
                    }
                } else {
                    _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("refused")])
                }
                Issue.record("Expected a pending synchronous restore to refuse the write")
            } catch StorageError.backendError(let underlying) {
                #expect(underlying.contains("synchronous restore"))
            } catch {
                Issue.record("Expected a backend error, got \(error)")
            }
            if testCase == .transaction {
                #expect(await blockRan.ran == false)
            }
            #expect(try await storage.rowStore.count(table: "items", where: nil) == 0)
            #expect(try await storage.synchronousLevel() == 0)
        }

        if testCase == .transaction {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.insert(table: "items", values: ["id": .text("accepted")])
            }
        } else {
            _ = try await storage.rowStore.insert(table: "items", values: ["id": .text("accepted")])
        }
        #expect(try await storage.synchronousLevel() == 1)
        #expect(try await storage.rowStore.count(
            table: "items", where: .eq(Column(table: "items", name: "id"), .text("accepted"))) == 1)
        #expect(await storage.bulkWriteCheckpointCount() - checkpointsBefore == 0)
        await storage.close()
    }

    @Test
    func closeWithPendingRestore() async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-bulk-close-pending")
        let url = dir.appendingPathComponent("estate.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await storage.open(schema: SchemaDeclaration(
            kitID: "BulkDurability", version: 1,
            tables: [TableDeclaration(name: "items", columns: [.text("id")], primaryKey: ["id"])]))
        await storage.failNextSynchronousRestores(2)
        do {
            try await storage.withBulkWrites(options: .relaxedDurability) {
                for id in ["one", "two", "three"] {
                    _ = try await storage.rowStore.insert(table: "items", values: ["id": .text(id)])
                }
            }
            Issue.record("Expected a synchronous restore error")
        } catch StorageError.backendError(let underlying) {
            #expect(underlying.contains("synchronous restore"))
        } catch {
            Issue.record("Expected a backend error, got \(error)")
        }
        await storage.close()
        let walBytes = ((try? FileManager.default.attributesOfItem(atPath: url.path + "-wal")[.size]) as? Int64) ?? 0
        #expect(walBytes > 0)
    }
}

import Foundation
import PersistenceKit
@testable import PersistenceKitInMemory
import Testing

@Suite("Migrate failure leaves declarations (InMemory)")
struct MigrateFailureDeclarationsInMemoryTests {

    static let kitID = "MigrateOwner"

    private static let baseRecords = TableDeclaration(
        name: "records", columns: [.uuid("id"), .text("name")], primaryKey: ["id"])

    private static let changedRecords = TableDeclaration(
        name: "records", columns: [.uuid("id"), .text("name"), .uuid("ref_id", nullable: true)],
        primaryKey: ["id"])

    private static let scoreColumn = ColumnDeclaration(
        name: "score", type: .int, nullable: false, defaultValue: .int(0))

    private static let pinnedRecords = TableDeclaration(
        name: "records", columns: [.uuid("id"), .text("name"), scoreColumn, .uuid("ref_id")],
        primaryKey: ["id"])

    private static let laterRecords = TableDeclaration(
        name: "records",
        columns: [.uuid("id"), .text("name"), .uuid("ref_id", nullable: true), scoreColumn, .uuid("tag")],
        primaryKey: ["id"])

    private static let linkedTable = TableDeclaration(
        name: "linked", columns: [.uuid("id"), .uuid("ref_id", nullable: true)], primaryKey: ["id"])

    private static let sideTable = TableDeclaration(
        name: "side_table", columns: [.uuid("id"), .text("note")], primaryKey: ["id"])

    static func baseLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 1, tables: [baseRecords],
            migrations: [Migration(fromVersion: 0, toVersion: 1, operations: [])])
    }

    private static func holeLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 3, tables: [changedRecords, sideTable],
            migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: []),
                Migration(fromVersion: 2, toVersion: 3, operations: [
                    .addColumn(table: "records", column: .uuid("ref_id", nullable: true)),
                ]),
            ])
    }

    private static func failingLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 2, tables: [pinnedRecords, sideTable],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: "records", column: scoreColumn),
                .addColumn(table: "records", column: .uuid("ref_id")),
            ])])
    }

    private static func laterHopFailingLayout() -> SchemaDeclaration {
        SchemaDeclaration(kitID: kitID, version: 3, tables: [laterRecords, linkedTable],
            migrations: [
                Migration(fromVersion: 0, toVersion: 1, operations: []),
                Migration(fromVersion: 1, toVersion: 2, operations: [
                    .addColumn(table: "records", column: .uuid("ref_id", nullable: true)),
                ]),
                Migration(fromVersion: 2, toVersion: 3, operations: [
                    .addColumn(table: "records", column: scoreColumn),
                    .addColumn(table: "records", column: .uuid("tag")),
                ]),
            ])
    }

    static let refID = UUID(uuidString: "5E1F0000-0000-4000-8000-000000000001")!

    @Test func inMemoryLadderHoleOutsideTransactionLeavesDeclarations() async throws {
        let storage = makeStorage()
        try await openBase(storage)
        do {
            try await storage.runAdmittedLadder(Self.holeLayout())
            Issue.record("a migrate with no hop from the stored version must be refused")
        } catch StorageError.migrationFailed(let version, _) {
            #expect(version == 1, "the refusal must name the stored version 1")
        } catch {
            Issue.record("expected the ladder-hole refusal, got \(error)")
        }
        try await expectDeclarationsUnchanged(storage)
    }

    @Test func inMemoryFailedHopOutsideTransactionLeavesDeclarations() async throws {
        let storage = makeStorage()
        try await openBase(storage)
        do {
            try await storage.runAdmittedLadder(Self.failingLayout())
            Issue.record("a hop whose second operation fails must throw")
        } catch StorageError.migrationFailed(let version, _) {
            #expect(version == 2, "the failed hop is the 1 to 2 hop, so the error names version 2 (\(version))")
        } catch {
            Issue.record("expected migrationFailed from the failed hop, got \(error)")
        }
        try await expectDeclarationsUnchanged(storage)
    }

    @Test func inMemoryLadderHoleCaughtThenCommittedLeavesDeclarations() async throws {
        let storage = makeStorage()
        try await openBase(storage)
        try await storage.transaction { _ in
            do {
                try await storage.runAdmittedLadder(Self.holeLayout())
                Issue.record("a migrate with no hop from the stored version must be refused")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 1, "the refusal must name the stored version 1")
            } catch {
                Issue.record("expected the ladder-hole refusal, got \(error)")
            }
        }
        try await expectDeclarationsUnchanged(storage)
    }

    @Test func inMemoryFailedHopCaughtThenCommittedLeavesDeclarations() async throws {
        let storage = makeStorage()
        try await openBase(storage)
        try await storage.transaction { _ in
            do {
                try await storage.runAdmittedLadder(Self.failingLayout())
                Issue.record("a hop whose second operation fails must throw")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 2, "the failed hop is the 1 to 2 hop, so the error names version 2 (\(version))")
            } catch {
                Issue.record("expected migrationFailed from the failed hop, got \(error)")
            }
        }
        try await expectDeclarationsUnchanged(storage)
    }

    @Test func inMemoryFailedFirstHopOutsideTransactionDropsNewTable() async throws {
        let storage = makeStorage()
        try await openBase(storage)
        do {
            try await storage.runAdmittedLadder(Self.failingLayout())
            Issue.record("a first hop whose second operation fails must throw")
        } catch StorageError.migrationFailed(let version, _) {
            #expect(version == 2, "the failed hop is the 1 to 2 hop, so the error names version 2 (\(version))")
        } catch {
            Issue.record("expected migrationFailed from the failed first hop, got \(error)")
        }
        await expectSideTableRefused(storage)
        try await expectDeclarationsUnchanged(storage)
    }

    @Test func inMemoryFailedFirstHopCaughtThenCommittedDropsNewTable() async throws {
        let storage = makeStorage()
        try await openBase(storage)
        try await storage.transaction { _ in
            do {
                try await storage.runAdmittedLadder(Self.failingLayout())
                Issue.record("a first hop whose second operation fails must throw")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 2, "the failed hop is the 1 to 2 hop, so the error names version 2 (\(version))")
            } catch {
                Issue.record("expected migrationFailed from the failed first hop, got \(error)")
            }
        }
        await expectSideTableRefused(storage)
        try await expectDeclarationsUnchanged(storage)
    }

    @Test func inMemoryLaterHopFailureOutsideTransactionKeepsCommittedLayout() async throws {
        let storage = makeStorage()
        let seeded = try await openBase(storage)
        do {
            try await storage.runAdmittedLadder(Self.laterHopFailingLayout())
            Issue.record("a later hop whose second operation fails must throw")
        } catch StorageError.migrationFailed(let version, _) {
            #expect(version == 3, "the failed hop is the 2 to 3 hop, so the error names version 3 (\(version))")
        } catch {
            Issue.record("expected migrationFailed from the later hop, got \(error)")
        }
        try await expectCommittedHopKept(storage, seeded: seeded)
    }

    @Test func inMemoryLaterHopFailureCaughtThenCommittedKeepsCommittedLayout() async throws {
        let storage = makeStorage()
        let seeded = try await openBase(storage)
        try await storage.transaction { _ in
            do {
                try await storage.runAdmittedLadder(Self.laterHopFailingLayout())
                Issue.record("a later hop whose second operation fails must throw")
            } catch StorageError.migrationFailed(let version, _) {
                #expect(version == 3, "the failed hop is the 2 to 3 hop, so the error names version 3 (\(version))")
            } catch {
                Issue.record("expected migrationFailed from the later hop, got \(error)")
            }
        }
        try await expectCommittedHopKept(storage, seeded: seeded)
    }
}

import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitTestSupport
@testable import PersistenceKitSQLite
import SQLite3
import Testing

@Suite("With indices dropped: registration", .persistenceScratchDirectory)
struct WithIndicesDroppedRegistrationTests: WithIndicesDroppedFixture {
    @Test func openExistingRegistrationSurvivesRollback() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.v1)
        do {
            try await storage.transaction { _ in
                try await migrateSchema(of: storage, to: Self.v2, admission: mintSchemaUpgradeAdmission())
                try await storage.openExisting(schema: Self.v2)
                throw BlockFailure.sample
            }
            Issue.record("expected rollback")
        } catch BlockFailure.sample {}
        do {
            try await storage.withIndicesDropped(["X"]) { }
        } catch {
            Issue.record("openExisting declaration must survive rollback: \(error)")
        }
        #expect(try Self.indexSQL("X", at: url) == ["CREATE INDEX \"X\" ON \"items\" (\"value\")"])
        await storage.close()
    }

    @Test func openExistingSameNameDeclarationSurvivesRollback() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.v1)
        do {
            try await storage.transaction { _ in
                try await migrateSchema(of: storage, to: Self.v2, admission: mintSchemaUpgradeAdmission())
                try await storage.openExisting(schema: Self.v2Other)
                throw BlockFailure.sample
            }
            Issue.record("expected rollback")
        } catch BlockFailure.sample {}
        do {
            try await storage.withIndicesDropped(["X"]) { }
        } catch {
            Issue.record("openExisting declaration must survive rollback: \(error)")
        }
        #expect(try Self.indexSQL("X", at: url) == ["CREATE INDEX \"X\" ON \"items\" (\"id\")"])
        await storage.close()
    }

    @Test func rollbackUnregistersAnIndexDeclaredInsideTheTransaction() async throws {
        let (storage, url) = try Self.makeStorage()
        try await storage.open(schema: Self.v1)
        do {
            try await storage.transaction { _ in
                try await migrateSchema(of: storage, to: Self.v2, admission: mintSchemaUpgradeAdmission())
                throw BlockFailure.sample
            }
            Issue.record("expected rollback")
        } catch BlockFailure.sample {}
        let flag = Flag()
        do {
            try await storage.withIndicesDropped(["X"]) { await flag.set() }
            Issue.record("expected invalidQuery")
        } catch let error as StorageError {
            #expect(error == .invalidQuery(detail: "withIndicesDropped: index \"X\" is not declared on this storage"))
        }
        #expect(await !flag.ran)
        #expect(try Self.indexSQL("X", at: url).isEmpty)
        await storage.close()
    }

    @Test func openExistingDeclaresIndices() async throws {
        let (first, url) = try Self.makeStorage()
        try await first.open(schema: Self.schema)
        await first.close()
        let storage = try SQLiteStorage(configuration: Self.configuration(url))
        try await storage.openExisting(schema: Self.schema)
        try await storage.withIndicesDropped(["A"]) { () async throws in
            #expect(try Self.indexSQL("A", at: url).isEmpty)
        }
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        await storage.close()
    }

    @Test func migrateHealsACrashedAwayIndex() async throws {
        let (first, url) = try Self.makeStorage()
        try await first.open(schema: Self.schema)
        await first.close()
        try Self.execute("DROP INDEX A", at: url)
        #expect(try Self.indexSQL("A", at: url).isEmpty)
        let storage = try SQLiteStorage(configuration: Self.configuration(url))
        try await migrateSchema(of: storage, to: Self.schemaV2, admission: mintSchemaUpgradeAdmission())
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        await storage.close()
    }

    @Test func recreatesAPartialIndex() async throws {
        let (storage, url) = try Self.makeStorage()
        let schema = SchemaDeclaration(kitID: "PartialIndex", version: 1, tables: [Self.table],
            indices: [IndexDeclaration(name: "X", table: "items", columns: ["value"], predicate: .eq(Column(table: "items", name: "id"), .text("active")))])
        try await storage.open(schema: schema)
        let before = try Self.indexSQL("X", at: url)
        #expect(before.count == 1)
        try await storage.withIndicesDropped(["X"]) { () async throws in
            #expect(try Self.indexSQL("X", at: url).isEmpty)
        }
        #expect(try Self.indexSQL("X", at: url) == before)
        await storage.close()
    }

    @Test func aCrashInsideTheWindowHealsAtTheNextLadderRun() async throws {
        let (first, url) = try Self.makeStorage()
        try await first.open(schema: Self.schema)
        await first.close()
        try Self.execute("DROP INDEX A", at: url)
        #expect(try Self.indexSQL("A", at: url).isEmpty)
        let reopened = try SQLiteStorage(configuration: Self.configuration(url))
        try await migrateSchema(of: reopened, to: Self.schemaV2, admission: mintSchemaUpgradeAdmission())
        #expect(try Self.indexSQL("A", at: url) == ["CREATE INDEX \"A\" ON \"items\" (\"value\")"])
        await reopened.close()
    }
}

import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
import PersistenceKitTestSupport

extension SchemaKitRenameTests {


    @Test func rolledBackMigrateLeavesOldDeclarations() async throws {
        let storage = try makeStorage()
        try await storage.migrate(to: Self.baseLayout(kitID: "OldKit"))
        try await storage.open(schema: SchemaDeclaration(kitID: "OtherKit", version: 1, tables: []))

        await #expect(throws: RenameRollback.self) {
            try await storage.transaction { _ in
                try await migrateSchema(of: storage, to: Self.changedLayout(kitID: "OldKit", version: 2), admission: mintSchemaUpgradeAdmission())
                throw RenameRollback()
            }
        }
        #expect(try await storage.currentSchemaVersion(for: "OldKit") == 1,
                "the ledger row must roll back with the transaction")

        try await seedBaseDrawer(storage)
        try await expectBaseShape(storage)

        do {
            try await storage.migrate(to: Self.baseLayout(kitID: "OtherKit"))
        } catch {
            Issue.record("a kit declaring the base layout must match the restored declaration, got \(error)")
        }
        await expectNotOwner(storage, kitID: "NewKit", version: 2)

        _ = try await storage.rowStore.delete(table: "drawers", where: .isTrue)
        try await migrateSchema(of: storage, to: Self.changedLayout(kitID: "OldKit", version: 2), admission: mintSchemaUpgradeAdmission())
        #expect(try await storage.currentSchemaVersion(for: "OldKit") == 2)
        let refID = UUID()
        try await seedDrawer(storage, refID: refID)
        try await expectRefIDShape(storage, refID: refID)
        await storage.close()
    }

    @Test func renameThenMigrateUnderNewIdThenRollbackLeavesOldLayoutUnderOldId() async throws {
        let storage = try makeStorage()
        try await storage.migrate(to: Self.baseLayout(kitID: "OldKit"))

        await #expect(throws: RenameRollback.self) {
            try await storage.transaction { _ in
                let outcome = try await storage.renameSchemaKit(from: "OldKit", to: "NewKit")
                #expect(outcome == .renamed(version: 1))
                try await migrateSchema(of: storage, to: Self.changedLayout(kitID: "NewKit", version: 2), admission: mintSchemaUpgradeAdmission())
                throw RenameRollback()
            }
        }
        #expect(try await storage.currentSchemaVersion(for: "OldKit") == 1,
                "the ledger row must roll back with the transaction")
        #expect(try await storage.currentSchemaVersion(for: "NewKit") == 0,
                "no ledger row may exist under the new id after the rollback")

        try await seedBaseDrawer(storage)
        try await expectBaseShape(storage)
        await expectNotOwner(storage, kitID: "NewKit", version: 2)
        await storage.close()
    }

    @Test func committedMigrateKeepsNewDeclarations() async throws {
        let storage = try makeStorage()
        try await storage.migrate(to: Self.baseLayout(kitID: "OldKit"))
        try await storage.open(schema: SchemaDeclaration(kitID: "OtherKit", version: 1, tables: []))

        try await storage.transaction { _ in
            try await migrateSchema(of: storage, to: Self.changedLayout(kitID: "OldKit", version: 2), admission: mintSchemaUpgradeAdmission())
        }
        #expect(try await storage.currentSchemaVersion(for: "OldKit") == 2)

        let refID = UUID()
        try await seedDrawer(storage, refID: refID)
        try await expectRefIDShape(storage, refID: refID)

        do {
            try await storage.migrate(to: Self.baseLayout(kitID: "OtherKit"))
            Issue.record("the committed changed layout must refuse a kit declaring the base layout")
        } catch StorageError.constraintViolation(let detail) {
            #expect(detail.contains("conflicting declarations"),
                    "the refusal must name the conflicting declarations (\(detail))")
            #expect(detail.contains("drawers"), "the refusal must name drawers (\(detail))")
        } catch {
            Issue.record("expected a constraintViolation for OtherKit, got \(error)")
        }
        await storage.close()
    }

    @Test func rolledBackMigrateThatAddsATableLeavesItUnregistered() async throws {
        let storage = try makeStorage()
        try await storage.migrate(to: Self.baseLayout(kitID: "OldKit"))

        await #expect(throws: RenameRollback.self) {
            try await storage.transaction { _ in
                try await migrateSchema(of: storage, to: Self.addedTableLayout(kitID: "OldKit", version: 2), admission: mintSchemaUpgradeAdmission())
                throw RenameRollback()
            }
        }
        #expect(try await storage.currentSchemaVersion(for: "OldKit") == 1,
                "the ledger row must roll back with the transaction")

        let otherLayout = SchemaDeclaration(kitID: "OtherKit", version: 1, tables: [
            TableDeclaration(name: "extra", columns: [.uuid("id"), .int("count")], primaryKey: ["id"]),
        ])
        do {
            try await storage.migrate(to: otherLayout)
            #expect(try await storage.currentSchemaVersion(for: "OtherKit") == 1)
        } catch {
            Issue.record("the rolled-back table must not stay registered, so OtherKit may declare it; got \(error)")
        }
        await storage.close()
    }
}

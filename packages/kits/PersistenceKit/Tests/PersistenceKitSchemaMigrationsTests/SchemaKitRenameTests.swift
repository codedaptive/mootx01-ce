import PersistenceKitSchemaMigrations
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import Testing
import PersistenceKitTestSupport

@Suite(.persistenceScratchDirectory)
struct SchemaKitRenameTests {
    @Test func rowMovesWithItsVersionAndSecondCallIsNoOp() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: SchemaDeclaration(kitID: "OldKit", version: 1, tables: []))
        try await migrateSchema(of: storage, to: ladder(kitID: "OldKit"), admission: mintSchemaUpgradeAdmission())
        #expect(try await storage.currentSchemaVersion(for: "OldKit") == 3)
        #expect(try await probeRows(storage) == 1)

        let first = try await storage.renameSchemaKit(from: "OldKit", to: "NewKit")
        #expect(first == .renamed(version: 3))
        #expect(try await storage.currentSchemaVersion(for: "NewKit") == 3)
        #expect(try await storage.currentSchemaVersion(for: "OldKit") == 0)

        let second = try await storage.renameSchemaKit(from: "OldKit", to: "NewKit")
        #expect(second == .noRow)
        #expect(try await storage.currentSchemaVersion(for: "NewKit") == 3)
        await storage.close()
    }

    @Test func renamedKitSkipsLadderAndUnrenamedKitRunsIt() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: SchemaDeclaration(kitID: "OldKit", version: 1, tables: []))
        try await migrateSchema(of: storage, to: ladder(kitID: "OldKit"), admission: mintSchemaUpgradeAdmission())
        #expect(try await probeRows(storage) == 1)
        _ = try await storage.renameSchemaKit(from: "OldKit", to: "NewKit")

        try await storage.open(schema: ladder(kitID: "NewKit"))
        #expect(try await probeRows(storage) == 1)
        #expect(try await storage.currentSchemaVersion(for: "NewKit") == 3)

        try await expectRefusedThenSeedRow(storage, ladder(kitID: "UnrenamedKit"))
        #expect(try await probeRows(storage) == 1)
        try await migrateSchema(of: storage, to: ladder(kitID: "UnrenamedKit"), admission: mintSchemaUpgradeAdmission())
        #expect(try await probeRows(storage) == 2)
        await storage.close()
    }

    @Test func bothIdsPresentIsAConflictThatChangesNothing() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: SchemaDeclaration(kitID: "OldKit", version: 1, tables: []))
        try await storage.open(schema: SchemaDeclaration(kitID: "NewKit", version: 2, tables: []))

        let outcome = try await storage.renameSchemaKit(from: "OldKit", to: "NewKit")
        #expect(outcome == .conflict(oldVersion: 1, newVersion: 2))
        #expect(try await storage.currentSchemaVersion(for: "OldKit") == 1)
        #expect(try await storage.currentSchemaVersion(for: "NewKit") == 2)
        await storage.close()
    }

    @Test func otherRowsAreUntouched() async throws {
        let storage = try makeStorage()
        try await storage.open(schema: SchemaDeclaration(kitID: "OldKit", version: 4, tables: []))
        try await storage.open(schema: SchemaDeclaration(kitID: "Bystander", version: 7, tables: []))
        _ = try await storage.renameSchemaKit(from: "OldKit", to: "NewKit")
        #expect(try await storage.currentSchemaVersion(for: "Bystander") == 7)
        #expect(try await storage.currentSchemaVersion(for: "NewKit") == 4)
        await storage.close()
    }

    @Test func renameMovesTableOwnershipSoMigrateUnderNewIdReplacesDeclaration() async throws {
        let storage = try makeStorage()
        try await storage.migrate(to: Self.baseLayout(kitID: "OldKit"))

        let outcome = try await storage.renameSchemaKit(from: "OldKit", to: "NewKit")
        #expect(outcome == .renamed(version: 1))

        try await migrateSchema(of: storage, to: Self.changedLayout(kitID: "NewKit", version: 2), admission: mintSchemaUpgradeAdmission())
        #expect(try await storage.currentSchemaVersion(for: "NewKit") == 2)

        let refID = UUID()
        try await seedDrawer(storage, refID: refID)
        try await expectRefIDShape(storage, refID: refID)
        await storage.close()
    }

    @Test func renameInsideTransactionMovesOwnershipBeforeCommit() async throws {
        let storage = try makeStorage()
        try await storage.migrate(to: Self.baseLayout(kitID: "OldKit"))

        try await storage.transaction { _ in
            let outcome = try await storage.renameSchemaKit(from: "OldKit", to: "NewKit")
            #expect(outcome == .renamed(version: 1))
            try await migrateSchema(of: storage, to: Self.changedLayout(kitID: "NewKit", version: 2), admission: mintSchemaUpgradeAdmission())
        }

        #expect(try await storage.currentSchemaVersion(for: "NewKit") == 2)
        let refID = UUID()
        try await seedDrawer(storage, refID: refID)
        try await expectRefIDShape(storage, refID: refID)
        await storage.close()
    }

    @Test func rolledBackRenameLeavesTableOwnershipWithOldId() async throws {
        let storage = try makeStorage()
        try await storage.migrate(to: Self.baseLayout(kitID: "OldKit"))

        await #expect(throws: RenameRollback.self) {
            try await storage.transaction { _ in
                let outcome = try await storage.renameSchemaKit(from: "OldKit", to: "NewKit")
                #expect(outcome == .renamed(version: 1))
                throw RenameRollback()
            }
        }
        #expect(try await storage.currentSchemaVersion(for: "OldKit") == 1,
                "the ledger row must roll back with the transaction")
        #expect(try await storage.currentSchemaVersion(for: "NewKit") == 0,
                "no ledger row may exist under the new id after the rollback")

        await expectNotOwner(storage, kitID: "NewKit", version: 2)

        try await migrateSchema(of: storage, to: Self.changedLayout(kitID: "OldKit", version: 2), admission: mintSchemaUpgradeAdmission())
        #expect(try await storage.currentSchemaVersion(for: "OldKit") == 2)
        let refID = UUID()
        try await seedDrawer(storage, refID: refID)
        try await expectRefIDShape(storage, refID: refID)
        await storage.close()
    }

    @Test func noRowAndConflictRenamesMoveNoTableOwnership() async throws {
        let orphaned = try makeStorage()
        try await orphaned.open(schema: SchemaDeclaration(kitID: "bootstrap", version: 1, tables: []))
        try await orphaned.open(schema: Self.baseLayout(kitID: "OrphanKit"))
        let clearRow = Migration(fromVersion: 1, toVersion: 2, operations: [
            .custom(sqlite: "DELETE FROM _storagekit_migrations WHERE kit_id = 'OrphanKit'", postgresql: nil)
        ])
        try await migrateSchema(of: orphaned, to: SchemaDeclaration(
            kitID: "bootstrap", version: 2, tables: [], migrations: [clearRow]), admission: mintSchemaUpgradeAdmission())
        #expect(try await orphaned.currentSchemaVersion(for: "OrphanKit") == 0)
        let noRow = try await orphaned.renameSchemaKit(from: "OrphanKit", to: "TargetKit")
        #expect(noRow == .noRow)
        await expectNotOwner(orphaned, kitID: "TargetKit", version: 1)
        await orphaned.close()
        let conflicted = try makeStorage()
        try await conflicted.migrate(to: Self.baseLayout(kitID: "OldKit"))
        try await conflicted.open(schema: SchemaDeclaration(kitID: "NewKit", version: 2, tables: []))

        let conflict = try await conflicted.renameSchemaKit(from: "OldKit", to: "NewKit")
        #expect(conflict == .conflict(oldVersion: 1, newVersion: 2))
        await expectNotOwner(conflicted, kitID: "NewKit", version: 3)
        await conflicted.close()
    }
}

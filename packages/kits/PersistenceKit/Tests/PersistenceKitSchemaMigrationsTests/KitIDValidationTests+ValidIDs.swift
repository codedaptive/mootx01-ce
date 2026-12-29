import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension SQLiteKitIDValidationTests {


    @Test func sqliteKitIDSQLIdentifierFailurePrecedesInvalidID() async throws {
        let storage = try makeStorage(PersistenceScratchDirectory.url("kit-id-order.sqlite"))
        for kitID in Self.invalidKitIDs {
            let tableFailure = SchemaDeclaration(kitID: kitID, version: 1, tables: [
                TableDeclaration(name: "a\"b", columns: [.text("id")], primaryKey: ["id"]),
            ])
            let migrationFailure = SchemaDeclaration(kitID: kitID, version: 2, tables: [], migrations: [
                Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "a b")]),
            ])
            for route in Route.allCases {
                let label = "\(route) with kit ID \(kitID.debugDescription)"
                await Self.expectInvalidIdentifier("\(label), table a\"b", named: "a\"b") {
                    try await route.run(storage, tableFailure)
                }
                await Self.expectInvalidIdentifier("\(label), migration a b", named: "a b") {
                    try await route.run(storage, migrationFailure)
                }
            }
        }
        await storage.close()
    }


    @Test func sqliteKitIDPrintableASCIIRegistrationAndRename() async throws {
        let storage = try makeStorage(PersistenceScratchDirectory.url("kit-id-valid.sqlite"))
        try await storage.open(schema: SchemaDeclaration(kitID: "Bystander", version: 7, tables: []))

        for (index, kitID) in Self.validKitIDs.enumerated() {
            let schema = SchemaDeclaration(kitID: kitID, version: 1, tables: [Self.validTable(index)])
            try await storage.open(schema: schema)
            try await storage.openExisting(schema: schema)
            try await storage.migrate(to: schema)
            #expect(try await storage.schemaLedgerVersion(for: kitID) == .version(1),
                    "\(kitID.debugDescription) must read version 1")

            let moved = "moved_\(index)"
            #expect(try await storage.renameSchemaKit(from: kitID, to: moved) == .renamed(version: 1))
            #expect(try await storage.currentSchemaVersion(for: kitID) == 0)
            #expect(try await storage.renameSchemaKit(from: moved, to: kitID) == .renamed(version: 1))
            #expect(try await storage.schemaLedgerVersion(for: kitID) == .version(1))
            #expect(try await storage.renameSchemaKit(from: "NoSuchKit_\(index)", to: kitID) == .noRow)
            #expect(try await storage.renameSchemaKit(from: "Bystander", to: kitID)
                    == .conflict(oldVersion: 7, newVersion: 1))
        }
        await storage.close()
    }
}

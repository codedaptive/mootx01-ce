import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

@Suite("Table-name registration refusal (SQLite)", .persistenceScratchDirectory)
struct TableNameRegistrationTests {


    @Test("R1 open refuses a table named a\"b and creates no table")
    func openRefusesQuoteInTableName() async throws {
        let url = PersistenceScratchDirectory.url("r1-open.sqlite")
        let storage = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegR1", version: 1, tables: [table("a\"b")])
        await expectRefused(named: "a\"b") { try await storage.open(schema: schema) }
        await storage.close()
        #expect(try tableNames(at: url).isEmpty)
    }

    @Test("R1 openExisting refuses a table named a\"b and leaves the file as it was")
    func openExistingRefusesQuoteInTableName() async throws {
        let url = PersistenceScratchDirectory.url("r1-existing.sqlite")
        try await seedValidEstate(at: url)
        let before = try tableNames(at: url)
        let reader = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegSeed", version: 1, tables: [table("t_ok"), table("a\"b")])
        await expectRefused(named: "a\"b") { try await reader.openExisting(schema: schema) }
        await reader.close()
        #expect(try tableNames(at: url) == before)
    }


    @Test("R2 open refuses a table named 9abc and creates no table")
    func openRefusesLeadingDigitTableName() async throws {
        let url = PersistenceScratchDirectory.url("r2-open.sqlite")
        let storage = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegR2", version: 1, tables: [table("9abc")])
        await expectRefused(named: "9abc") { try await storage.open(schema: schema) }
        await storage.close()
        #expect(try tableNames(at: url).isEmpty)
    }

    @Test("R2 openExisting refuses a table named 9abc and leaves the file as it was")
    func openExistingRefusesLeadingDigitTableName() async throws {
        let url = PersistenceScratchDirectory.url("r2-existing.sqlite")
        try await seedValidEstate(at: url)
        let before = try tableNames(at: url)
        let reader = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegSeed", version: 1, tables: [table("t_ok"), table("9abc")])
        await expectRefused(named: "9abc") { try await reader.openExisting(schema: schema) }
        await reader.close()
        #expect(try tableNames(at: url) == before)
    }


    @Test("R3 open refuses an index on table bad-name and does not create t_ok")
    func openRefusesIndexOnBadTable() async throws {
        let url = PersistenceScratchDirectory.url("r3-open.sqlite")
        let storage = try makeStorage(url)
        let schema = SchemaDeclaration(
            kitID: "RegR3", version: 1, tables: [table("t_ok")],
            indices: [IndexDeclaration(name: "idx_bad", table: "bad-name", columns: ["id"])])
        await expectRefused(named: "bad-name") { try await storage.open(schema: schema) }
        await storage.close()
        #expect(try tableNames(at: url).isEmpty)
    }

    @Test("R3 openExisting refuses an index on table bad-name and leaves the file as it was")
    func openExistingRefusesIndexOnBadTable() async throws {
        let url = PersistenceScratchDirectory.url("r3-existing.sqlite")
        try await seedValidEstate(at: url)
        let before = try tableNames(at: url)
        let reader = try makeStorage(url)
        let schema = SchemaDeclaration(
            kitID: "RegSeed", version: 1, tables: [table("t_ok")],
            indices: [IndexDeclaration(name: "idx_bad", table: "bad-name", columns: ["id"])])
        await expectRefused(named: "bad-name") { try await reader.openExisting(schema: schema) }
        await reader.close()
        #expect(try tableNames(at: url) == before)
    }


    @Test("R4 migrate refuses a createTable named x\"y and keeps the stored version at 1")
    func migrateRefusesQuoteInCreateTable() async throws {
        let url = PersistenceScratchDirectory.url("r4.sqlite")
        let storage = try makeStorage(url)
        try await storage.open(schema: SchemaDeclaration(kitID: "RegR4", version: 1, tables: [table("t_ok")]))
        let before = try tableNames(at: url)
        let v2 = SchemaDeclaration(kitID: "RegR4", version: 2, tables: [table("t_ok")], migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [.createTable(table("x\"y"))]),
        ])
        await expectRefused(named: "x\"y") { try await storage.migrate(to: v2) }
        #expect(try await storage.currentSchemaVersion() == 1)
        #expect(try tableNames(at: url) == before)
        await storage.close()
    }


    @Test("R5 open names the first failing table in declaration order")
    func openNamesFirstFailingTable() async throws {
        let url = PersistenceScratchDirectory.url("r5-open.sqlite")
        let storage = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegR5", version: 1, tables: [
            table("t_ok"), table("a\"b"), table("9abc"),
        ])
        await expectRefused(named: "a\"b") { try await storage.open(schema: schema) }
        await storage.close()
        #expect(try tableNames(at: url).isEmpty)
    }

    @Test("R5 openExisting names the first failing table in declaration order")
    func openExistingNamesFirstFailingTable() async throws {
        let url = PersistenceScratchDirectory.url("r5-existing.sqlite")
        try await seedValidEstate(at: url)
        let before = try tableNames(at: url)
        let reader = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegSeed", version: 1, tables: [
            table("t_ok"), table("a\"b"), table("9abc"),
        ])
        await expectRefused(named: "a\"b") { try await reader.openExisting(schema: schema) }
        await reader.close()
        #expect(try tableNames(at: url) == before)
    }

}

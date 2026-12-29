// InMemoryTableNameRegistrationTests.swift
//
// R-85 registration refusal on the InMemory backend, through open(schema:)
// and migrate(to:). Each entry checks every table name its declaration carries
// before it changes any state, and throws StorageError.invalidIdentifier(name:)
// carrying the first failing name in declaration order. A refused call leaves
// nothing behind: no table of the declared names exists, and the stored schema
// version is unchanged.
//
// InMemory has no openExisting (the protocol default throws featureGated) and
// no catalog to list, so "no table" is checked by probing each declared name
// with a row count: a table the storage does not hold makes the row store
// throw invalidQuery ("count: table X not found").
//
// C2 extends the refusal to every column name and index name a declaration
// carries (R1-R9 under "C2", in InMemoryTableNameRegistrationTests+ColumnAndIndexNames.swift).
// R1-R6 are declarations refused on open and R7-R9 are migrations refused on
// migrate. The backend exposes no column catalog, so the migrate cases check
// the stored version and that the table is
// still present, not its column list. The pass vector shows a reserved-word
// column and index name register and a row round-trip through the public
// rowStore.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import Testing

struct InMemoryTableNameRegistrationTests {

    /// A fresh in-memory estate. Each case gets its own, so one case's tables
    /// cannot satisfy another's "no table" probe.
    func makeStorage() -> InMemoryStorage {
        InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    }

    /// A valid one-column table.
    func table(_ name: String) -> TableDeclaration {
        TableDeclaration(name: name, columns: [.text("id")], primaryKey: ["id"])
    }

    /// True when the storage holds no table called `name`. A missing table
    /// makes the row store's count throw invalidQuery. Any other outcome,
    /// including an unexpected error, counts as present, so the probe fails
    /// closed.
    func isAbsent(_ name: String, in storage: InMemoryStorage) async -> Bool {
        do {
            _ = try await storage.rowStore.count(table: name, where: nil)
            return false
        } catch StorageError.invalidQuery {
            return true
        } catch {
            return false
        }
    }

    /// Asserts that `body` throws invalidIdentifier naming `name`. The payload
    /// is compared as UTF-8 bytes, so a name the backend normalised before
    /// reporting it fails the case.
    func expectRefused(
        named name: String,
        sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () async throws -> Void
    ) async {
        do {
            try await body()
            Issue.record("the call accepted the name \(Array(name.unicodeScalars))", sourceLocation: sourceLocation)
        } catch StorageError.invalidIdentifier(let reported) {
            #expect(Array(reported.utf8) == Array(name.utf8),
                    "reported \(Array(reported.unicodeScalars)), expected \(Array(name.unicodeScalars))",
                    sourceLocation: sourceLocation)
        } catch {
            Issue.record("expected invalidIdentifier(name: \(name)), got \(error)", sourceLocation: sourceLocation)
        }
    }

    // MARK: R1: a table named a"b

    /// R1, open: a table named `a"b` is refused with that exact name, and no
    /// table of that name exists afterwards.
    @Test("R1 open refuses a table named a\"b and creates no table")
    func openRefusesQuoteInTableName() async throws {
        let storage = makeStorage()
        let schema = SchemaDeclaration(kitID: "IMRegR1", version: 1, tables: [table("a\"b")])
        await expectRefused(named: "a\"b") { try await storage.open(schema: schema) }
        #expect(await isAbsent("a\"b", in: storage))
    }

    // MARK: R2: a table named 9abc

    /// R2, open: a table name that starts with a digit is refused with its
    /// exact name, and no table of that name exists afterwards.
    @Test("R2 open refuses a table named 9abc and creates no table")
    func openRefusesLeadingDigitTableName() async throws {
        let storage = makeStorage()
        let schema = SchemaDeclaration(kitID: "IMRegR2", version: 1, tables: [table("9abc")])
        await expectRefused(named: "9abc") { try await storage.open(schema: schema) }
        #expect(await isAbsent("9abc", in: storage))
    }

    // MARK: R3: an index whose table is bad-name

    /// R3, open: a valid table `t_ok` declared alongside an index on the table
    /// `bad-name` is refused with `bad-name`. `t_ok` is not created, because
    /// the whole declaration is checked before any state is merged.
    @Test("R3 open refuses an index on table bad-name and does not create t_ok")
    func openRefusesIndexOnBadTable() async throws {
        let storage = makeStorage()
        let schema = SchemaDeclaration(
            kitID: "IMRegR3", version: 1, tables: [table("t_ok")],
            indices: [IndexDeclaration(name: "idx_bad", table: "bad-name", columns: ["id"])])
        await expectRefused(named: "bad-name") { try await storage.open(schema: schema) }
        #expect(await isAbsent("t_ok", in: storage))
        #expect(await isAbsent("bad-name", in: storage))
    }

    // MARK: R4: migrate to v2 with a createTable named x"y

    /// R4, migrate: a v1 estate is migrated to a v2 whose migration creates a
    /// table named `x"y`. The migration is refused with that name, the stored
    /// schema version stays at 1, and no table of that name exists.
    @Test("R4 migrate refuses a createTable named x\"y and keeps the stored version at 1")
    func migrateRefusesQuoteInCreateTable() async throws {
        let storage = makeStorage()
        try await storage.open(schema: SchemaDeclaration(kitID: "IMRegR4", version: 1, tables: [table("t_ok")]))
        let v2 = SchemaDeclaration(kitID: "IMRegR4", version: 2, tables: [table("t_ok")], migrations: [
            Migration(fromVersion: 1, toVersion: 2, operations: [.createTable(table("x\"y"))]),
        ])
        await expectRefused(named: "x\"y") { try await storage.migrate(to: v2) }
        #expect(try await storage.currentSchemaVersion() == 1)
        #expect(await isAbsent("x\"y", in: storage))
    }

    // MARK: R5: declaration order

    /// R5, open: the declaration is [`t_ok`, `a"b`, `9abc`]. Two names fail;
    /// the error names `a"b`, the first failing name in declaration order, and
    /// not `9abc`. No table is created.
    @Test("R5 open names the first failing table in declaration order")
    func openNamesFirstFailingTable() async throws {
        let storage = makeStorage()
        let schema = SchemaDeclaration(kitID: "IMRegR5", version: 1, tables: [
            table("t_ok"), table("a\"b"), table("9abc"),
        ])
        await expectRefused(named: "a\"b") { try await storage.open(schema: schema) }
        #expect(await isAbsent("t_ok", in: storage))
        #expect(await isAbsent("a\"b", in: storage))
    }
}

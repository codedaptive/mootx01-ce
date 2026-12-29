// PostgreSQLTableNameRegistrationTests.swift
//
// R-85 registration refusal on PostgreSQL, through open(schema:) and
// migrate(to:), the two entries the PostgreSQL backend implements (it has no
// openExisting). Each entry checks every table name its declaration carries
// before any DDL runs, and throws StorageError.invalidIdentifier(name:)
// carrying the first failing name in declaration order. A refused call leaves
// nothing behind: the database holds no table, the stored schema version is
// unchanged, and the table list is the same as it was before the call.
//
// Live on POSTGRES_TEST_URL (without it a recorded skip, or a failure when
// POSTGRES_TEST_REQUIRED is exactly 1); each case runs on a database of its
// own, so the "no table" check sees only what this case did.
//
// C2 extends the same refusal to every column name and index name a
// declaration carries (R1-R9 under "C2" in
// PostgreSQLTableNameRegistrationTests+ColumnAndIndexNames.swift). R1-R6 are declarations refused
// on open, and R7-R9 are migrations refused on migrate. The pass vector shows a
// reserved-word column and index name register, and a row round-trip through
// the public rowStore.

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

struct PostgreSQLTableNameRegistrationTests {

    // MARK: R1: a table named a"b

    /// R1, open: a table named `a"b` is refused with that exact name, and the
    /// database holds no table afterwards.
    @Test("R1 open refuses a table named a\"b and creates no table", .freshPostgreSQLDatabase)
    func openRefusesQuoteInTableName() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let schema = SchemaDeclaration(kitID: "PGRegR1", version: 1, tables: [table("a\"b")])
            await expectRefused(named: "a\"b") { try await storage.open(schema: schema) }
        }
        #expect(try await tables(in: url).isEmpty)
    }

    // MARK: R2: a table named 9abc

    /// R2, open: a table name that starts with a digit is refused with its
    /// exact name, and the database holds no table afterwards.
    @Test("R2 open refuses a table named 9abc and creates no table", .freshPostgreSQLDatabase)
    func openRefusesLeadingDigitTableName() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let schema = SchemaDeclaration(kitID: "PGRegR2", version: 1, tables: [table("9abc")])
            await expectRefused(named: "9abc") { try await storage.open(schema: schema) }
        }
        #expect(try await tables(in: url).isEmpty)
    }

    // MARK: R3: an index whose table is bad-name

    /// R3, open: a valid table `t_ok` declared alongside an index on the table
    /// `bad-name` is refused with `bad-name`. `t_ok` is not created, because
    /// the whole declaration is checked before any DDL runs.
    @Test("R3 open refuses an index on table bad-name and does not create t_ok", .freshPostgreSQLDatabase)
    func openRefusesIndexOnBadTable() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let schema = SchemaDeclaration(
                kitID: "PGRegR3", version: 1, tables: [table("t_ok")],
                indices: [IndexDeclaration(name: "idx_bad", table: "bad-name", columns: ["id"])])
            await expectRefused(named: "bad-name") { try await storage.open(schema: schema) }
        }
        #expect(try await tables(in: url).isEmpty)
    }

    // MARK: R4: migrate to v2 with a createTable named x"y

    /// R4, migrate: a v1 estate is migrated to a v2 whose migration creates a
    /// table named `x"y`. The migration is refused with that name, the stored
    /// schema version stays at 1, and the table list is unchanged.
    @Test("R4 migrate refuses a createTable named x\"y and keeps the stored version at 1", .freshPostgreSQLDatabase)
    func migrateRefusesQuoteInCreateTable() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: SchemaDeclaration(kitID: "PGRegR4", version: 1, tables: [table("t_ok")]))
            let before = try await tables(in: url)
            let v2 = SchemaDeclaration(kitID: "PGRegR4", version: 2, tables: [table("t_ok")], migrations: [
                Migration(fromVersion: 1, toVersion: 2, operations: [.createTable(table("x\"y"))]),
            ])
            await expectRefused(named: "x\"y") { try await storage.migrate(to: v2) }
            #expect(try await storage.currentSchemaVersion() == 1)
            #expect(try await tables(in: url) == before)
        }
    }

    // MARK: R5: declaration order

    /// R5, open: the declaration is [`t_ok`, `a"b`, `9abc`]. Two names fail;
    /// the error names `a"b`, the first failing name in declaration order, and
    /// not `9abc`. The database holds no table afterwards.
    @Test("R5 open names the first failing table in declaration order", .freshPostgreSQLDatabase)
    func openNamesFirstFailingTable() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let schema = SchemaDeclaration(kitID: "PGRegR5", version: 1, tables: [
                table("t_ok"), table("a\"b"), table("9abc"),
            ])
            await expectRefused(named: "a\"b") { try await storage.open(schema: schema) }
        }
        #expect(try await tables(in: url).isEmpty)
    }

}

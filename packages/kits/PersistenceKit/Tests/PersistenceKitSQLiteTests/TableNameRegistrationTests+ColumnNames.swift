// TableNameRegistrationTests+ColumnNames.swift
// TableNameRegistrationTests: C2 R1-R6, column and index names refused on open and openExisting.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

extension TableNameRegistrationTests {

    // MARK: C2: column and index names, refused at registration
    //
    // R1-R6 are declarations refused on open and openExisting. Each case varies
    // exactly one identifier and keeps the rest of the declaration valid, so the
    // refusal can only come from that one name. The refused name must be the
    // error payload, and the file must hold no new table afterwards.

    /// C2 R1, open: a column named `a"b` on t_ok is refused with that exact name,
    /// and no table is created.
    @Test("C2 R1 open refuses a column named a\"b and creates no table")
    func refusesColumnWithQuote() async throws {
        let url = PersistenceScratchDirectory.url("c2-r1-open.sqlite")
        let storage = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegC2R1", version: 1,
                                       tables: [table("t_ok", columns: ["c_1", "a\"b"])])
        await expectRefused(named: "a\"b") { try await storage.open(schema: schema) }
        await storage.close()
        #expect(try tableNames(at: url).isEmpty)
    }

    /// C2 R1, openExisting: the same refusal against an existing file, which is
    /// left as it was.
    @Test("C2 R1 openExisting refuses a column named a\"b and leaves the file as it was")
    func refusesColumnWithQuoteOnExisting() async throws {
        let url = PersistenceScratchDirectory.url("c2-r1-existing.sqlite")
        try await seedValidEstate(at: url)
        let before = try tableNames(at: url)
        let reader = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegSeed", version: 1,
                                       tables: [table("t_ok", columns: ["c_1", "a\"b"])])
        await expectRefused(named: "a\"b") { try await reader.openExisting(schema: schema) }
        await reader.close()
        #expect(try tableNames(at: url) == before)
        #expect(try columnNames(of: "t_ok", at: url) == ["id"])
    }

    /// C2 R2, open: a column named `bad-name` is refused with that exact name.
    @Test("C2 R2 open refuses a column named bad-name and creates no table")
    func refusesColumnWithHyphen() async throws {
        let url = PersistenceScratchDirectory.url("c2-r2-open.sqlite")
        let storage = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegC2R2", version: 1,
                                       tables: [table("t_ok", columns: ["c_1", "bad-name"])])
        await expectRefused(named: "bad-name") { try await storage.open(schema: schema) }
        await storage.close()
        #expect(try tableNames(at: url).isEmpty)
    }

    /// C2 R2, openExisting: the same refusal against an existing file, which is
    /// left as it was.
    @Test("C2 R2 openExisting refuses a column named bad-name and leaves the file as it was")
    func refusesColumnWithHyphenOnExisting() async throws {
        let url = PersistenceScratchDirectory.url("c2-r2-existing.sqlite")
        try await seedValidEstate(at: url)
        let before = try tableNames(at: url)
        let reader = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegSeed", version: 1,
                                       tables: [table("t_ok", columns: ["c_1", "bad-name"])])
        await expectRefused(named: "bad-name") { try await reader.openExisting(schema: schema) }
        await reader.close()
        #expect(try tableNames(at: url) == before)
        #expect(try columnNames(of: "t_ok", at: url) == ["id"])
    }

    /// C2 R3, open: a column named `1col` (a leading digit) is refused with that
    /// exact name.
    @Test("C2 R3 open refuses a column named 1col and creates no table")
    func refusesColumnWithLeadingDigit() async throws {
        let url = PersistenceScratchDirectory.url("c2-r3-open.sqlite")
        let storage = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegC2R3", version: 1,
                                       tables: [table("t_ok", columns: ["c_1", "1col"])])
        await expectRefused(named: "1col") { try await storage.open(schema: schema) }
        await storage.close()
        #expect(try tableNames(at: url).isEmpty)
    }

    /// C2 R3, openExisting: the same refusal against an existing file, which is
    /// left as it was.
    @Test("C2 R3 openExisting refuses a column named 1col and leaves the file as it was")
    func refusesColumnWithLeadingDigitOnExisting() async throws {
        let url = PersistenceScratchDirectory.url("c2-r3-existing.sqlite")
        try await seedValidEstate(at: url)
        let before = try tableNames(at: url)
        let reader = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegSeed", version: 1,
                                       tables: [table("t_ok", columns: ["c_1", "1col"])])
        await expectRefused(named: "1col") { try await reader.openExisting(schema: schema) }
        await reader.close()
        #expect(try tableNames(at: url) == before)
        #expect(try columnNames(of: "t_ok", at: url) == ["id"])
    }

    /// C2 R4, open: a column named `é` (U+00E9, a non-ASCII letter that SQLite
    /// would accept unquoted) is refused with that exact name.
    @Test("C2 R4 open refuses a column named e-acute and creates no table")
    func refusesColumnWithNonASCIILetter() async throws {
        let url = PersistenceScratchDirectory.url("c2-r4-open.sqlite")
        let storage = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegC2R4", version: 1,
                                       tables: [table("t_ok", columns: ["c_1", "\u{e9}"])])
        await expectRefused(named: "\u{e9}") { try await storage.open(schema: schema) }
        await storage.close()
        #expect(try tableNames(at: url).isEmpty)
    }

    /// C2 R4, openExisting: the same refusal against an existing file, which is
    /// left as it was.
    @Test("C2 R4 openExisting refuses a column named e-acute and leaves the file as it was")
    func refusesColumnWithNonASCIILetterOnExisting() async throws {
        let url = PersistenceScratchDirectory.url("c2-r4-existing.sqlite")
        try await seedValidEstate(at: url)
        let before = try tableNames(at: url)
        let reader = try makeStorage(url)
        let schema = SchemaDeclaration(kitID: "RegSeed", version: 1,
                                       tables: [table("t_ok", columns: ["c_1", "\u{e9}"])])
        await expectRefused(named: "\u{e9}") { try await reader.openExisting(schema: schema) }
        await reader.close()
        #expect(try tableNames(at: url) == before)
        #expect(try columnNames(of: "t_ok", at: url) == ["id"])
    }

    /// C2 R5, open: an index named `idx"x` on t_ok(c_1) is refused with that
    /// exact name, and no table is created.
    @Test("C2 R5 open refuses an index named idx\"x and creates no table")
    func refusesIndexNameWithQuote() async throws {
        let url = PersistenceScratchDirectory.url("c2-r5-open.sqlite")
        let storage = try makeStorage(url)
        let schema = SchemaDeclaration(
            kitID: "RegC2R5", version: 1, tables: [table("t_ok", columns: ["c_1"])],
            indices: [IndexDeclaration(name: "idx\"x", table: "t_ok", columns: ["c_1"])])
        await expectRefused(named: "idx\"x") { try await storage.open(schema: schema) }
        await storage.close()
        #expect(try tableNames(at: url).isEmpty)
    }

    /// C2 R5, openExisting: the same refusal against an existing file, which is
    /// left as it was.
    @Test("C2 R5 openExisting refuses an index named idx\"x and leaves the file as it was")
    func refusesIndexNameWithQuoteOnExisting() async throws {
        let url = PersistenceScratchDirectory.url("c2-r5-existing.sqlite")
        try await seedValidEstate(at: url)
        let before = try tableNames(at: url)
        let reader = try makeStorage(url)
        let schema = SchemaDeclaration(
            kitID: "RegSeed", version: 1, tables: [table("t_ok", columns: ["c_1"])],
            indices: [IndexDeclaration(name: "idx\"x", table: "t_ok", columns: ["c_1"])])
        await expectRefused(named: "idx\"x") { try await reader.openExisting(schema: schema) }
        await reader.close()
        #expect(try tableNames(at: url) == before)
        #expect(try columnNames(of: "t_ok", at: url) == ["id"])
    }

    /// C2 R6, open: an index `idx_ok` on t_ok whose column list is `c_1`, `c"d`
    /// is refused with the listed column `c"d`, and no table is created.
    @Test("C2 R6 open refuses an index listing column c\"d and creates no table")
    func refusesIndexListingQuotedColumn() async throws {
        let url = PersistenceScratchDirectory.url("c2-r6-open.sqlite")
        let storage = try makeStorage(url)
        let schema = SchemaDeclaration(
            kitID: "RegC2R6", version: 1, tables: [table("t_ok", columns: ["c_1"])],
            indices: [IndexDeclaration(name: "idx_ok", table: "t_ok", columns: ["c_1", "c\"d"])])
        await expectRefused(named: "c\"d") { try await storage.open(schema: schema) }
        await storage.close()
        #expect(try tableNames(at: url).isEmpty)
    }

    /// C2 R6, openExisting: the same refusal against an existing file, which is
    /// left as it was.
    @Test("C2 R6 openExisting refuses an index listing column c\"d and leaves the file as it was")
    func refusesIndexListingQuotedColumnOnExisting() async throws {
        let url = PersistenceScratchDirectory.url("c2-r6-existing.sqlite")
        try await seedValidEstate(at: url)
        let before = try tableNames(at: url)
        let reader = try makeStorage(url)
        let schema = SchemaDeclaration(
            kitID: "RegSeed", version: 1, tables: [table("t_ok", columns: ["c_1"])],
            indices: [IndexDeclaration(name: "idx_ok", table: "t_ok", columns: ["c_1", "c\"d"])])
        await expectRefused(named: "c\"d") { try await reader.openExisting(schema: schema) }
        await reader.close()
        #expect(try tableNames(at: url) == before)
        #expect(try columnNames(of: "t_ok", at: url) == ["id"])
    }
}

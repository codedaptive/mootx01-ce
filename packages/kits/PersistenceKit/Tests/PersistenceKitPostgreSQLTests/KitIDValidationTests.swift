// KitIDValidationTests.swift
//
// The kit ID rule (S-115) on PostgreSQL. A kit ID must be non-empty printable
// ASCII, bytes 0x21 through 0x7E inclusive. Registration (open, openExisting,
// migrate) and both inputs of renameSchemaKit refuse any other ID with
// StorageError.constraintViolation, before the ledger, DDL, a row or a declaration
// changes. The SQL identifier walk runs first (I-21).
//
// Live: each case runs on a database of its own (`.freshPostgreSQLDatabase`). With
// no POSTGRES_TEST_URL the trait fails or skips the case, as the other PostgreSQL
// suites do; the body never runs without a database. Each case closes its storage
// on success and on error, before it returns: a pool dropped unclosed traps in
// PostgresNIO and hides the result.
//
// Each registration case gives every route a declaration it would accept if the ID
// were valid. This isolates kit-ID validation from version and completeness
// mismatches, which also report constraintViolation.
//
// What a refusal must leave unchanged: the whole ledger (`moot._storagekit_meta`,
// read as sorted key=value lines, which covers invalid kit IDs without binding them
// into a query), the ledger readings of the valid kits, whether the database holds
// no tables, each table's existence and complete typed row values, the physical columns
// of `drawers` (read from the catalog), and the probe/drawers notifications. A sentinel
// proves each observed feed is live.
// A registration that incorrectly succeeds is caught by the probe that closes
// each registration case: a narrower declaration of the probe table, which a wider
// declaration left behind by that registration would not match.

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

// Hang guard for a live sentinel that a defective observer never delivers.
@Suite(.timeLimit(.minutes(5)))
struct PostgreSQLKitIDValidationTests {

    // MARK: - Registration on a fresh estate

    /// On a fresh estate every route refuses every invalid kit ID with constraintViolation and leaves the
    /// snapshot as it was. Each route is given a declaration it would accept for a valid ID. The routes run
    /// in turn on one database, so a refusal that wrote anything would show before the next route runs.
    /// Each of the 33 refusals compares before/after ledger and catalog snapshots;
    /// the raw reads share one admin connection throughout the test.
    @Test(.freshPostgreSQLDatabase) func postgresKitIDRegistrationRejectsInvalidWithoutMutation() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await withStorage(url) { storage in
            try await PostgreSQLTestDatabase.withStatements(in: url) { read in
                let stream = storage.observer.observe(table: "kit_id_refused_probe", events: [.insert, .update, .delete])

                for kitID in Self.invalidKitIDs {
                    for route in Route.allCases {
                        let label = "\(route) with kit ID \(kitID.debugDescription)"
                        let before = await snapshot(storage, read, kits: [], tables: Self.refusedTables)
                        await Self.expectConstraintViolation(label) {
                            try await route.run(storage, Self.acceptable(route, kitID: kitID))
                        }
                        let after = await snapshot(storage, read, kits: [], tables: Self.refusedTables)
                        let diff = Self.changes(before, after)
                        #expect(diff.isEmpty, "\(label) changed state: \(diff)")
                    }
                }

                await expectProbeAccepted(storage, stream)
            }
        }
    }

    // MARK: - Registration on a populated estate

    /// On a populated estate every route refuses every invalid kit ID with constraintViolation and leaves the
    /// whole ledger, the `drawers` rows and physical columns, and the probe table as they were.
    /// The 33 before/after snapshot pairs read three kit versions, populated rows,
    /// the whole ledger and physical columns, with one admin connection throughout the test.
    @Test(.freshPostgreSQLDatabase) func postgresKitIDPopulatedRegistrationRefusalPreservesState() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await withStorage(url) { storage in
            try await PostgreSQLTestDatabase.withStatements(in: url) { read in
                try await populate(storage)
                let stream = storage.observer.observe(table: "kit_id_refused_probe", events: [.insert, .update, .delete])

                for kitID in Self.invalidKitIDs {
                    for route in Route.allCases {
                        let label = "\(route) with kit ID \(kitID.debugDescription)"
                        let before = await snapshot(storage, read, kits: Self.populatedKits, tables: Self.refusedTables)
                        await Self.expectConstraintViolation(label) {
                            try await route.run(storage, Self.acceptable(route, kitID: kitID))
                        }
                        let after = await snapshot(storage, read, kits: Self.populatedKits, tables: Self.refusedTables)
                        let diff = Self.changes(before, after)
                        #expect(diff.isEmpty, "\(label) changed state: \(diff)")
                    }
                }

                await expectProbeAccepted(storage, stream)
            }
        }
    }

    // MARK: - Rename

    /// Both inputs of renameSchemaKit are refused for every invalid kit ID. All fresh pairs precede
    /// the fixture and sentinel writes, so the database remains fresh throughout those refusals.
    /// Each refused pair leaves the whole ledger and complete typed rows unchanged. Each phase
    /// subscribes before its refusals and ends with a sentinel, which must be the feed's first change.
    /// The 88 rename pairs each take two snapshots of five kit versions, complete
    /// rows, the whole ledger and physical columns; all snapshots share one admin connection.
    // slow: 88 refusal cases each read five kit versions, typed rows, the whole ledger and catalog columns before and after.
    @Test(.freshPostgreSQLDatabase) func postgresKitIDRenameRejectsInvalidWithoutMutation() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await withStorage(url) { storage in
            try await PostgreSQLTestDatabase.withStatements(in: url) { read in
                let freshStream = storage.observer.observe(table: "drawers", events: [.insert, .update, .delete])
                for kitID in Self.invalidKitIDs {
                    await expectRenamesRefused(storage, read, pairs: [(kitID, "NewKit"), ("OldKit", kitID), (kitID, kitID)])
                }
                // Only after every fresh-state refusal, create the table for the feed's live sentinel.
                try await storage.open(schema: Self.baseLayout("OldKit"))
                try await expectSentinelFirst(storage, freshStream, table: "drawers", extraValues: ["name": .text("fresh sentinel")])

                try await populate(storage)
                let stream = storage.observer.observe(table: "drawers", events: [.insert, .update, .delete])
                for kitID in Self.invalidKitIDs {
                    await expectRenamesRefused(storage, read, pairs: [
                        (kitID, "FreshNew"), ("OldKit", kitID), (kitID, kitID), (kitID, "NewKit"), ("NoSuchKit", kitID),
                    ])
                }
                try await expectSentinelFirst(storage, stream, table: "drawers", extraValues: ["name": .text("populated sentinel")])
            }
        }
    }

    // MARK: - SQL identifier order

    /// For every route, an invalid kit ID with an invalid table name (or migration name) is reported by that
    /// name, as the SQL walk runs before the kit ID check.
    @Test(.freshPostgreSQLDatabase) func postgresKitIDSQLIdentifierFailurePrecedesInvalidID() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await withStorage(url) { storage in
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
        }
    }

    // MARK: - Valid IDs

    /// Every valid kit ID registers through open, openExisting and migrate, reads its version, and takes part in
    /// a rename: a renamed row keeps its version, a move back restores it, an absent old ID reads noRow, and a
    /// present target reads conflict. Punctuation IDs are opened, read back and migrated as well.
    @Test(.freshPostgreSQLDatabase) func postgresKitIDPrintableASCIIRegistrationAndRename() async throws {
        let url = try #require(PostgreSQLTestDatabase.url)
        try await withStorage(url) { storage in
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
        }
    }
}

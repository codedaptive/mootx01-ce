// UpgradePostgreSQLEstateTests+ArchiveFixtures.swift
//
// UpgradePostgreSQLEstateTests' archive fixtures on the live PostgreSQL database: the
// estate-ID schema, the expected lines, and the queries the archive's checks read.

#if os(macOS)
import ArgumentParser
import Foundation
@_spi(Testing) import GeniusLocusKit
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import SubstrateTypes
import Testing
@testable import MootInstallerCore
@testable import mootx01

extension DrainClosesEstateTests.UpgradePostgreSQLEstateTests {
    /// The archive's printed lines for a `pk_` schema holding `items` (a table with
    /// a primary key, so `items_pkey` is its key index). The header counts both
    /// relations. The table line comes first because `items` sorts before
    /// `items_pkey` by bytes, which is the order the helper returns them.
    static func expectedArchiveLines(schema: String, tableArchived: String, indexArchived: String) -> [String] {
        [
            "  ✓ PostgreSQL estate-ID schemas: moved 2 relation(s) into moot_archive (manifest _moot_archive_manifest); nothing deleted",
            "    \(schema).items -> moot_archive.\(tableArchived)",
            "    \(schema).items_pkey -> moot_archive.\(indexArchived)",
        ]
    }

    /// A fresh `pk_` schema name in the estate-ID form: `pk_` and 32 lower-case hex
    /// digits, which the archive's predicate accepts.
    static func estateIDSchemaName() -> String {
        "pk_" + UUID().uuidString.lowercased().replacingOccurrences(of: "-", with: "")
    }

    /// A `pk_` schema holding `items` (`label` TEXT PRIMARY KEY, `n` BIGINT) with
    /// one row per label, `n` counting from 1. The primary key gives the table its
    /// key index, `items_pkey`.
    static func createSourceSchema(_ url: String, schema: String, labels: [String]) async throws {
        _ = try await PostgreSQLTestDatabase.strings("CREATE SCHEMA \"\(schema)\"", in: url)
        _ = try await PostgreSQLTestDatabase.strings(
            "CREATE TABLE \"\(schema)\".\"items\" (\"label\" TEXT PRIMARY KEY, \"n\" BIGINT NOT NULL)", in: url)
        for (index, label) in labels.enumerated() {
            _ = try await PostgreSQLTestDatabase.strings(
                "INSERT INTO \"\(schema)\".\"items\" (\"label\", \"n\") VALUES (\(SQLQuoting.stringLiteral(label)), \(index + 1))",
                in: url)
        }
    }

    /// The archived name the server gives `schema.name`: `a_` plus the md5 of the
    /// dotted name. The expected names are read from the server, not rebuilt here,
    /// so a change to the naming rule fails the printed-line check instead of
    /// passing silently.
    static func archivedName(_ url: String, schema: String, name: String) async throws -> String {
        let values = try await PostgreSQLTestDatabase.strings(
            "SELECT 'a_' || md5(\(SQLQuoting.stringLiteral("\(schema).\(name)")))", in: url)
        guard values.count == 1, let value = values.first else {
            throw UpgradeFixtureError.noSingleRow(values.count)
        }
        return value
    }

    /// The number of relations `schema` still holds. Zero once the archive has moved
    /// every relation out of it.
    static func sourceRelationCountSQL(_ schema: String) -> String {
        """
        SELECT count(*)::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
         WHERE n.nspname = '\(schema)'
        """
    }

    /// The manifest's rows, each `archived_name|source_schema|source_name|relkind`.
    static func manifestRows(_ url: String) async throws -> [String] {
        try await PostgreSQLTestDatabase.strings("""
            SELECT "archived_name" || '|' || "source_schema" || '|' || "source_name" || '|' || "relkind"
              FROM "moot_archive"."_moot_archive_manifest" ORDER BY "archived_name" COLLATE "C"
            """, in: url)
    }

    /// Everything the ladder and the archive may change, as text: the audit table's
    /// columns, the manifest, the archive schema's relations, what the source schema
    /// still holds, and the archived table's rows. A second run must leave it equal.
    static func archiveState(_ url: String, schema: String, archived: String) async throws -> [String] {
        var state: [String] = []
        state += try await PostgreSQLTestDatabase.strings("""
            SELECT "column_name"::text FROM information_schema.columns
             WHERE table_schema = 'moot' AND table_name = '_storagekit_audit' ORDER BY "column_name"
            """, in: url)
        state += try await manifestRows(url)
        state += try await PostgreSQLTestDatabase.strings("""
            SELECT c.relname::text FROM pg_class c JOIN pg_namespace n ON n.oid = c.relnamespace
             WHERE n.nspname = 'moot_archive' ORDER BY 1
            """, in: url)
        state += try await PostgreSQLTestDatabase.strings(sourceRelationCountSQL(schema), in: url)
        state += try await PostgreSQLTestDatabase.strings(
            "SELECT \"label\" || ':' || \"n\"::text FROM \"moot_archive\".\(SQLQuoting.identifier(archived)) ORDER BY \"label\"",
            in: url)
        return state
    }

    /// A fixture query that did not return exactly one value.
    private enum UpgradeFixtureError: Error {
        case noSingleRow(Int)
    }
}
#endif

// UpgradePostgreSQLEstateTests+Archive.swift
//
// UpgradePostgreSQLEstateTests: the legacy-schema archive's move and printed lines, and a
// second run that prints and changes nothing.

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
    /// (b) The archive moves a `pk_<hex>` schema's relations into `moot_archive`
    /// during `mootx01 upgrade`. It records each move in `_moot_archive_manifest`,
    /// deletes nothing, leaves the source relations gone, and prints the contract
    /// lines exactly.
    @Test(.freshPostgreSQLDatabase)
    func upgradeMovesAnEstateIDSchemaIntoMootArchiveAndPrintsTheContractLines() async throws {
        let url = try #require(PostgreSQLTestDatabase.url, "the case lacks .freshPostgreSQLDatabase")
        let schema = Self.estateIDSchemaName()
        try await Self.createSourceSchema(url, schema: schema, labels: ["a", "b"])
        let tableArchived = try await Self.archivedName(url, schema: schema, name: "items")
        let indexArchived = try await Self.archivedName(url, schema: schema, name: "items_pkey")

        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try Self.registerEstate(url, in: scratch)

        let outcome = try await Self.runUpgrade(try Self.backfillCommand(), sinkDirectory: scratch.root)
        #expect(outcome.exit == nil, "the upgrade must succeed; it exited with \(String(describing: outcome.exit))")
        try #require(
            Self.contractLines(outcome.stdout) == Self.expectedArchiveLines(
                schema: schema, tableArchived: tableArchived, indexArchived: indexArchived),
            "the archive must print the contract lines exactly; stdout was: \(outcome.stdout)")

        // The source relations are gone from the estate-ID schema.
        #expect(try await PostgreSQLTestDatabase.strings(Self.sourceRelationCountSQL(schema), in: url) == ["0"],
                "the source schema must hold no relations after the move")

        // No rows deleted: the archived table holds both labels.
        #expect(try await PostgreSQLTestDatabase.strings(
            "SELECT count(*)::text FROM \"moot_archive\".\(SQLQuoting.identifier(tableArchived))", in: url) == ["2"],
                "the archived table keeps its row count")
        #expect(try await PostgreSQLTestDatabase.strings(
            "SELECT \"label\" FROM \"moot_archive\".\(SQLQuoting.identifier(tableArchived)) ORDER BY \"label\"", in: url) == ["a", "b"],
                "the archived table keeps its rows")

        // The manifest holds one row per moved relation, with its source and kind.
        let manifest = try await Self.manifestRows(url)
        #expect(manifest.sorted() == [
            "\(tableArchived)|\(schema)|items|r",
            "\(indexArchived)|\(schema)|items_pkey|i",
        ].sorted(), "the manifest must name both moved relations")
    }

    /// (c) A second run prints nothing from the ladder or the archive, and changes
    /// nothing they own. The first run is the precondition: it must have done both
    /// steps, or the second run proves nothing.
    @Test(.freshPostgreSQLDatabase)
    func secondUpgradeRunPrintsNothingFromTheLadderOrArchiveAndChangesNothing() async throws {
        let url = try #require(PostgreSQLTestDatabase.url, "the case lacks .freshPostgreSQLDatabase")
        try await Self.createPackedLayoutTable(url)
        try await Self.insertPackedLayoutRow(url, Self.legacyEvent())
        let schema = Self.estateIDSchemaName()
        try await Self.createSourceSchema(url, schema: schema, labels: ["a", "b"])
        let tableArchived = try await Self.archivedName(url, schema: schema, name: "items")
        let indexArchived = try await Self.archivedName(url, schema: schema, name: "items_pkey")

        let scratch = try Scratch()
        defer { scratch.tearDown() }
        try Self.registerEstate(url, in: scratch)

        // Precondition: the first run converts the audit table and moves the schema.
        let first = try await Self.runUpgrade(try Self.backfillCommand(), sinkDirectory: scratch.root)
        #expect(first.exit == nil, "the first upgrade must succeed; it exited with \(String(describing: first.exit))")
        try #require(
            Self.contractLines(first.stdout) == Self.expectedArchiveLines(
                schema: schema, tableArchived: tableArchived, indexArchived: indexArchived),
            "the first run must print the archive's lines; stdout was: \(first.stdout)")
        try #require(try await PostgreSQLTestDatabase.strings(Self.hlcPackedCountSQL, in: url) == ["0"],
                     "the first run must convert the audit table")
        let before = try await Self.archiveState(url, schema: schema, archived: tableArchived)

        let second = try await Self.runUpgrade(try Self.backfillCommand(), sinkDirectory: scratch.root)
        #expect(second.exit == nil, "the second upgrade must succeed; it exited with \(String(describing: second.exit))")
        #expect(Self.contractLines(second.stdout).isEmpty,
                "a second run prints nothing from the ladder or the archive; stdout was: \(second.stdout)")
        #expect(try await Self.archiveState(url, schema: schema, archived: tableArchived) == before,
                "a second run changes nothing the ladder or the archive owns")
    }
}
#endif

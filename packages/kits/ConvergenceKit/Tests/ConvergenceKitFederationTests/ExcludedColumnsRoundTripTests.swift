// ExcludedColumnsRoundTripTests.swift: column projection contract tests (R2) for manifest round-trip: excludedColumns survives JSON encode/decode.

import Testing
import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import PersistenceKit

@Suite("SyncedTable.excludedColumns — Codable round-trip")
struct ExcludedColumnsRoundTripTests {

    @Test("excludedColumns survives JSON encode/decode")
    func roundTripWithExcludedColumns() throws {
        let table = SyncedTable(
            name: "items",
            primaryKeyColumn: "id",
            excludedColumns: ["score", "cache", "derived"]
        )
        let data = try JSONEncoder().encode(table)
        let decoded = try JSONDecoder().decode(SyncedTable.self, from: data)
        #expect(decoded.excludedColumns == ["score", "cache", "derived"])
        #expect(decoded.name == "items")
    }

    @Test("JSON without excludedColumns decodes with empty set (backward compat)")
    func missingExcludedColumnsDecodesAsEmpty() throws {
        // Legacy JSON: the excludedColumns key is absent entirely.
        let json = """
        {"name":"notes","direction":"bidirectional","primaryKeyColumn":"id","conflictPolicy":"lastWriterWinsByHLC"}
        """.data(using: .utf8)!
        let decoded = try JSONDecoder().decode(SyncedTable.self, from: json)
        #expect(decoded.excludedColumns.isEmpty,
            "a legacy JSON payload without excludedColumns must decode to an empty set, not fail")
    }

    @Test("empty excludedColumns is omitted from JSON (wire compaction)")
    func emptyExcludedColumnsOmittedFromJSON() throws {
        let table = SyncedTable(name: "notes", primaryKeyColumn: "id")
        let data = try JSONEncoder().encode(table)
        let json = String(data: data, encoding: .utf8) ?? ""
        #expect(!json.contains("excludedColumns"),
            "empty excludedColumns must not appear in the JSON payload — reduces wire size for the common case")
    }

    // SyncManifest is not Codable, because the postApplyIntegrityHook closure cannot be
    // encoded. The round-trip contract therefore lives on SyncedTable, which stays Codable
    // and carries excludedColumns.
    @Test("synced tables with excludedColumns round-trip through JSON")
    func syncedTableRoundTrip() throws {
        let tables = [
            SyncedTable(
                name: "items",
                primaryKeyColumn: "id",
                excludedColumns: ["score"]
            ),
            SyncedTable(name: "log", primaryKeyColumn: "event_id"),
        ]
        let data = try JSONEncoder().encode(tables)
        let decoded = try JSONDecoder().decode([SyncedTable].self, from: data)
        let manifest = SyncManifest(
            kitID: "TestKit",
            schemaVersion: 3,
            zoneIdentifier: "zone-1",
            tables: decoded
        )
        #expect(manifest.table(named: "items")?.excludedColumns == ["score"])
        #expect(manifest.table(named: "log")?.excludedColumns.isEmpty == true)
    }
}

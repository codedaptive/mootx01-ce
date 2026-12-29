// VaultDatasetNonfiniteTextTests.swift
//
// Vault dataset import of FLOAT-hinted CSV cells. A cell
// whose float parse is nonfinite (NaN, infinity, overflow) keeps its parsed
// cell text; a finite parse stays FLOAT. Empty, missing and non-numeric cells
// keep their existing results.
//
// Each case runs the real seam: a dataset is filed in a source estate through
// kit.fileDataset, moot_vault_export writes its handle note and companion CSV,
// the CSV is replaced with the case's lines, moot_vault_import files it into a
// fresh estate, and the stored TypedValue is read from kit.datasetStore(for:).
// The job status does not report dataset filing, so the store read is the
// proof that the dataset and its rows exist.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import ServingLib
@testable import AriaMCP

/// `.serialized`: each case opens live in-memory estates and writes a scratch vault.
@Suite("Vault dataset nonfinite text", .serialized, .scratchDirectory)
struct VaultDatasetNonfiniteTextTests {

    // MARK: - Harness

    private func openEstate(
        in kit: GeniusLocusKit, owner: OwnerCredentials
    ) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
        return try await kit.open(
            storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
    }

    private func jobID(from launch: JSONValue) throws -> String {
        let data = try #require(launch.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
        return try #require(data["job_id"]?.stringValue)
    }

    /// Polls `moot_vault_job` up to 500 times, sleeping 10 ms after each running result.
    private func awaitTerminal(
        jobID: String, via dispatcher: ToolDispatcher
    ) async throws -> [String: JSONValue] {
        var data: [String: JSONValue] = [:]
        for _ in 0..<500 {
            let result = try await dispatcher.dispatch(
                name: "moot_vault_job",
                arguments: .object(["job_id": .string(jobID)]))
            data = try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
            if data["status"] != .string("running") { return data }
            try await Task.sleep(for: .milliseconds(10))
        }
        return data
    }

    /// Files a one-row dataset (key TEXT, v FLOAT) in a source estate, exports it,
    /// replaces its companion CSV with `lines` joined by `eol`, imports the vault
    /// into a fresh estate, and returns the stored rows keyed by `key`.
    /// `lines[0]` is the CSV header; the rest are data rows.
    private func importVaultCSV(
        _ lines: [String], eol: String = "\n"
    ) async throws -> [String: [String: TypedValue]] {
        let datasetID = UUID()
        let vault = ScratchDirectory.active
            .appendingPathComponent("vault-nonfinite-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: vault) }

        let kit = GeniusLocusKit()
        let source = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "vault-nonfinite-source"))
        try await kit.fileDataset(source, DatasetFilingFrame(
            datasetID: datasetID,
            schema: DatasetSchema(columns: [
                .init(name: "key", type: .text, nullable: true),
                .init(name: "v", type: .float, nullable: true),
            ]),
            rows: [["key": .text("seed"), "v": .float(1.5)]],
            columns: [
                DatasetColumnSummary(name: "key", dataType: "TEXT"),
                DatasetColumnSummary(name: "v", dataType: "FLOAT"),
            ],
            sourceDescription: "vault nonfinite text fixture",
            room: "nonfinite", addedBy: "vault-nonfinite-tests", udcCode: "000"),
            now: Date(timeIntervalSince1970: 1_700_000_000))

        // scope "believed": dataset handles are unconfirmed drawers, which the
        // default `exportable` scope skips.
        let exporter = ToolDispatcher(kit: kit, handle: source)
        let exportLaunch = try await exporter.dispatch(
            name: "moot_vault_export",
            arguments: .object(["vaultPath": .string(vault.path), "scope": .string("believed")]))
        let exportJob = try await awaitTerminal(
            jobID: try jobID(from: exportLaunch), via: exporter)
        try #require(exportJob["status"] == .string("complete"), "export did not complete: \(exportJob)")

        let enumerator = try #require(FileManager.default.enumerator(at: vault, includingPropertiesForKeys: nil))
        let csvURLs = enumerator.compactMap { $0 as? URL }.filter { $0.pathExtension == "csv" }
        try #require(csvURLs.count == 1, "one dataset companion CSV expected")
        try (lines.joined(separator: eol) + eol).write(to: csvURLs[0], atomically: true, encoding: .utf8)

        let target = try await openEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "vault-nonfinite-target"))
        let importer = ToolDispatcher(kit: kit, handle: target)
        let importLaunch = try await importer.dispatch(
            name: "moot_vault_import",
            arguments: .object(["vaultPath": .string(vault.path)]))
        let importJob = try await awaitTerminal(
            jobID: try jobID(from: importLaunch), via: importer)
        try #require(importJob["status"] == .string("complete"), "import did not complete: \(importJob)")

        // The job reports completion even when a dataset note is skipped, so the
        // dataset and its row count are required here.
        let store = try await kit.datasetStore(for: target)
        let stored = try await store.queryRows(
            id: datasetID, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
        try #require(stored.count == lines.count - 1,
            "dataset imported \(stored.count) of \(lines.count - 1) rows")
        var byKey: [String: [String: TypedValue]] = [:]
        for row in stored {
            guard case .text(let key)? = row.values["key"] else {
                Issue.record("stored row has no text key: \(row.values)")
                continue
            }
            byKey[key] = row.values
        }
        return byKey
    }

    // MARK: - Nonfinite spellings keep their parsed text

    /// NaN, infinity and overflow spellings accepted by both ports retain their
    /// exact parsed text, including case and sign.
    // Real dataset filing, export and import use two fresh estates to prove
    // stored value types rather than rendered JSON.
    @Test func vaultImportKeepsNonfiniteFloatSpellingsAsParsedText() async throws {
        let spellings = [
            "NaN", "nan", "NAN", "+NaN", "-NaN", "-nan",
            "inf", "INF", "+inf", "-inf", "infinity", "Infinity", "INFINITY",
            "+Infinity", "-Infinity",
            "1e309", "-1e309", "1e400",
        ]
        let rows = try await importVaultCSV(["key,v"] + spellings.map { "\($0),\($0)" })
        for spelling in spellings {
            let row = try #require(rows[spelling], "row \(spelling) was not imported")
            #expect(row["v"] == .text(spelling), "nonfinite cell \(spelling)")
        }
    }

    /// Cell text is trimmed and unquoted before the parse, and the trimmed text
    /// is what is kept. CRLF line endings are used for this case.
    @Test func vaultImportTrimsAndUnquotesFloatCellsBeforeNonfiniteText() async throws {
        let rows = try await importVaultCSV([
            "key,v",
            "padded-nan, NaN ",
            "quoted-neg-inf,\"-inf\"",
            "padded-infinity,  Infinity  ",
            "quoted-overflow,\"1e400\"",
            "quoted-comma,\"1,5\"",
            "quoted-finite,\"  2.5  \"",
        ], eol: "\r\n")
        let expected: [(key: String, value: TypedValue)] = [
            ("padded-nan", .text("NaN")),
            ("quoted-neg-inf", .text("-inf")),
            ("padded-infinity", .text("Infinity")),
            ("quoted-overflow", .text("1e400")),
            ("quoted-comma", .text("1,5")),
            ("quoted-finite", .float(2.5)),
        ]
        for (key, value) in expected {
            let row = try #require(rows[key], "row \(key) was not imported")
            #expect(row["v"] == value, "trimmed or quoted cell \(key)")
        }
    }

    // MARK: - Finite, empty, missing and non-numeric cells

    /// Finite spellings stay FLOAT, including the largest finite double and
    /// Int64.max, which is not exactly representable as Double.
    @Test func vaultImportKeepsFiniteFloatSpellingsAsFloat() async throws {
        let vectors: [(spelling: String, expected: Double)] = [
            ("0", 0),
            ("1.5", 1.5),
            ("-2.25", -2.25),
            ("1e-5", 1e-5),
            ("1e308", 1e308),
            ("-1e308", -1e308),
            ("1.7976931348623157e308", .greatestFiniteMagnitude),
            ("9223372036854775807", 0x1p63),
        ]
        let rows = try await importVaultCSV(
            ["key,v"] + vectors.map { "\($0.spelling),\($0.spelling)" })
        for vector in vectors {
            let row = try #require(rows[vector.spelling], "row \(vector.spelling) was not imported")
            #expect(row["v"] == .float(vector.expected), "finite cell \(vector.spelling)")
        }
    }

    /// An empty cell and a whitespace-only cell (trimmed to empty) become null,
    /// and so does an empty quoted cell.
    @Test func vaultImportKeepsEmptyFloatCellsAsNull() async throws {
        let rows = try await importVaultCSV([
            "key,v",
            "empty,",
            "blank,   ",
            "quoted-empty,\"\"",
        ])
        for key in ["empty", "blank", "quoted-empty"] {
            let row = try #require(rows[key], "row \(key) was not imported")
            #expect(row["v"] == .null, "empty cell \(key)")
        }
    }

    /// A header without the FLOAT column leaves every cell absent, which is null.
    @Test func vaultImportKeepsMissingFloatColumnAsNull() async throws {
        let rows = try await importVaultCSV(["key", "absent-1", "absent-2"])
        for key in ["absent-1", "absent-2"] {
            let row = try #require(rows[key], "row \(key) was not imported")
            #expect(row["v"] == .null, "missing column for \(key)")
        }
    }

    /// Non-numeric text in a FLOAT column keeps its parsed text.
    @Test func vaultImportKeepsNonNumericFloatCellsAsText() async throws {
        let cells = ["abc", "1.5x", "12 34", "--1", "NaNa"]
        let keys = cells.indices.map { "word-\($0)" }
        let rows = try await importVaultCSV(
            ["key,v"] + zip(keys, cells).map { "\($0),\($1)" })
        for (key, cell) in zip(keys, cells) {
            let row = try #require(rows[key], "row \(key) was not imported")
            #expect(row["v"] == .text(cell), "non-numeric cell \(cell)")
        }
    }

    // MARK: - Grammar control

    /// Swift parses this hex overflow as nonfinite; Rust rejects the spelling.
    /// Both retain the parsed cell text.
    @Test func vaultImportKeepsHexOverflowSpellingAsTextControl() async throws {
        let rows = try await importVaultCSV(["key,v", "hex-overflow,0x1p1024"])
        let row = try #require(rows["hex-overflow"], "row hex-overflow was not imported")
        #expect(row["v"] == .text("0x1p1024"))
    }
}

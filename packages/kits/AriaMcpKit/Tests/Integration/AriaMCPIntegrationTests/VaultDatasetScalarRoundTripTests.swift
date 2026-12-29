// Integration test: the vault dataset CSV round trip of the per-scalar quoting
// vector. It runs the real export and import jobs, which write and read files
// on the real disk in a scratch vault, and polls the job status on a real clock,
// so it is an integration test. The
// per-scalar quoting, parsing and path-guard suites are in the unit target
// (Tests/AriaMCPTests/ScalarQuotingTests.swift, VaultCSVScalarTests.swift,
// DatasetCSVScalarTests.swift and ManifestPathScalarTests.swift); both use the scalar fixtures in
// AriaMCPTestSupport (combining.swift, variation.swift and bytes.swift).

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// Vault dataset export then import, through the real export job and the real
/// import job, with values the Character-based code mangled.
@Suite("Vault dataset CSV round trip keeps grapheme-joined quotes and commas",
       .serialized, .scratchDirectory)
struct VaultDatasetScalarRoundTripTests {

    private func data(_ result: JSONValue) throws -> [String: JSONValue] {
        try #require(result.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
    }

    @Test("export then import returns every text value byte for byte")
    func roundTrip() async throws {
        let kit = GeniusLocusKit()
        let handleA = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "scalar-vault-src"))

        let values = [
            "a\"\(combining)b", "a\"\(variation)b", "a,\(combining)b",
            "say \"hi\"", "a,b", "plain",
        ]
        let datasetID = UUID()
        let rows: [[String: TypedValue]] = values.enumerated().map { index, value in
            ["id": .int(Int64(index)), "note": .text(value)]
        }
        _ = try await kit.fileDataset(handleA, DatasetFilingFrame(
            datasetID: datasetID,
            schema: DatasetSchema(
                columns: [ColumnDeclaration(name: "id", type: .int),
                          ColumnDeclaration(name: "note", type: .text)],
                primaryKeyColumn: nil),
            rows: rows,
            columns: [DatasetColumnSummary(name: "id", dataType: "INT"),
                      DatasetColumnSummary(name: "note", dataType: "TEXT")],
            sourceDescription: "scalar quoting round trip",
            room: "scalar-quoting",
            addedBy: "scalar-quoting-tests",
            udcCode: "000"), now: pinnedCaptureInstant)

        let vault = ScratchDirectory.active
            .appendingPathComponent("scalar-vault-\(UUID().uuidString)", isDirectory: true)
        defer { try? FileManager.default.removeItem(at: vault) }

        let dispatcherA = ToolDispatcher(kit: kit, handle: handleA)
        let exportLaunch = try await dispatcherA.dispatch(
            name: "moot_vault_export",
            arguments: .object(["vaultPath": .string(vault.path), "scope": .string("believed")]))
        let exportJob = try #require(try data(exportLaunch)["job_id"]?.stringValue)
        let exported = try await waitForJob(id: exportJob, via: dispatcherA)
        #expect(exported["status"] == .string("complete"))

        // The exported file is pinned by bytes: the header first, then the six
        // data rows compared as a set, because the store writes rows in its own
        // order and the contract does not fix one. Character-based escaping
        // round-trips inside Swift by accident (export and import both miss the
        // same quote), but writes fields Rust's reader splits or closes early.
        let csvFiles = (FileManager.default.enumerator(atPath: vault.path)?.allObjects as? [String] ?? [])
            .filter { $0.hasSuffix(".csv") }
        let csvPath = try #require(csvFiles.first, "export wrote no companion CSV")
        let csvBytes = Array(try Data(contentsOf: vault.appendingPathComponent(csvPath)))
        let csvLines = csvBytes.split(separator: 10).map { Array($0) }   // 10 = LF
        let expectedRows: [[UInt8]] = [
            "0,\"a\"\"\(combining)b\"",
            "1,\"a\"\"\(variation)b\"",
            "2,\"a,\(combining)b\"",
            "3,\"say \"\"hi\"\"\"",
            "4,\"a,b\"",
            "5,plain",
        ].map(bytes)
        let fileText = String(decoding: csvBytes, as: UTF8.self)
        #expect(csvLines.first == bytes("id,note"), "CSV header differs; file was:\n\(fileText)")
        #expect(csvLines.count == expectedRows.count + 1,
                "CSV has \(csvLines.count - 1) data rows, expected \(expectedRows.count); file was:\n\(fileText)")
        #expect(Set(csvLines.dropFirst()) == Set(expectedRows),
                "companion CSV rows differ from Rust's escaping; file was:\n\(fileText)")

        let handleB = try await openToolsTestEstate(
            in: kit, owner: OwnerCredentials(ownerIdentifier: "scalar-vault-dst"))
        let dispatcherB = ToolDispatcher(kit: kit, handle: handleB)
        let importLaunch = try await dispatcherB.dispatch(
            name: "moot_vault_import", arguments: .object(["vaultPath": .string(vault.path)]))
        let importJob = try #require(try data(importLaunch)["job_id"]?.stringValue)
        let imported = try await waitForJob(id: importJob, via: dispatcherB)
        #expect(imported["status"] == .string("complete"))

        // The import keeps the source dataset id (the handle note carries it).
        let storeB = try await kit.datasetStore(for: handleB)
        let back = try await storeB.queryRows(
            id: datasetID, predicate: nil, orderBy: [], limit: nil, offset: nil, columns: nil)
        var seen: [Int64: [UInt8]] = [:]
        for row in back {
            guard case .int(let id)? = row.values["id"], case .text(let note)? = row.values["note"] else {
                Issue.record("row lacks a typed id or note: \(row.values)")
                continue
            }
            seen[id] = bytes(note)
        }
        #expect(seen.count == values.count)
        for (index, value) in values.enumerated() {
            #expect(seen[Int64(index)] == bytes(value), "value \(index) changed across export and import")
        }
    }
}

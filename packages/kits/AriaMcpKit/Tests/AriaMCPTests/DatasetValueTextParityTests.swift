import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
import AriaMCPTestSupport
import ServingLib
@testable import AriaMCP

/// Regression gate and characterization for selected query/stats and the real
/// asynchronous vault export, checked against dataset_value_text_parity.json.
/// The regression gate for the Swift change in VaultTools+ExportDatasetCSVs.swift `typedValueToCSVText` (UUID CSV
/// cell lowercased) is the `uuid` case in the CSV loop of
/// selectedDatasetQueryStatsAndVaultCSVMatchFixture; it fails without that change.
/// The JSON query and stats rows for `uuid` already lowercase in DatasetTools+DirectJSONValue.swift,
/// so they pass either way. Every other case is unchanged Swift-authority
/// characterization, not a gate for a change in this unit.
/// S6 is checked separately: the selected dataset renderer does not call S6.
@Suite("Dataset value text parity", .serialized, .scratchDirectory)
struct DatasetValueTextParityTests {
    private static let ids: Set<String> = [
        "null", "false", "true", "int", "bitmap", "text", "uuid",
        "positive_zero", "negative_zero", "whole", "negative_whole", "fraction",
        "small_fixed", "small_exponent", "large_fixed", "large_exponent",
        "smallest_subnormal", "greatest_finite", "nan", "positive_infinity", "negative_infinity",
        "epoch", "pre_epoch", "negative_millisecond", "negative_fractional_second",
        "blob", "json", "hlc", "fingerprint", "array",
        "negative_quiet_nan", "positive_signaling_nan", "negative_signaling_nan",
        "year_9999_last_second", "year_10000", "year_100000", "year_1000000",
    ]

    private var fixtureURL: URL {
        URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../Conformance/dataset_value_text_parity.json").standardizedFileURL
    }

    private func cases() throws -> [[String: JSONValue]] {
        let root = try JSONValue.parse(Data(contentsOf: fixtureURL))
        try #require(root.objectValue?["version"] == .integer(1))
        let entries = try #require(root.objectValue?["cases"]?.arrayValue)
        let objects = try entries.map { try #require($0.objectValue) }
        let ids = try objects.map { try #require($0["id"]?.stringValue) }
        try #require(!ids.isEmpty && ids.count == Self.ids.count && Set(ids) == Self.ids,
            "unknown, duplicate or missing dataset value case")
        return objects
    }

    private func typed(_ entry: [String: JSONValue]) throws -> TypedValue {
        let type = try #require(entry["type"]?.stringValue)
        let value = try #require(entry["value"])
        switch type {
        case "null": return .null
        case "bool": return .bool(try #require(value.boolValue as Bool?))
        case "int": return .int(try #require(value.integerValue))
        case "bitmap": return .bitmap(try #require(value.integerValue))
        case "text": return .text(try #require(value.stringValue))
        case "float":
            let hex = try #require(value.stringValue)
            let bits = try #require(UInt64(hex, radix: 16))
            return .float(Double(bitPattern: bits))
        case "uuid":
            let text = try #require(value.stringValue)
            return .uuid(try #require(UUID(uuidString: text)))
        case "timestamp":
            return .timestamp(Date(timeIntervalSince1970: Double(try #require(value.integerValue)) / 1000))
        case "blob":
            try #require(value == .string("010203"), "unknown blob control")
            return .blob(Data([1, 2, 3]))
        case "json": return .json(Data(try #require(value.stringValue).utf8))
        case "hlc":
            try #require(value == .string("0000000000000000"), "unknown HLC control")
            return .hlc(.zero)
        case "fingerprint":
            try #require(value == .string(String(repeating: "0", count: 64)), "unknown fingerprint control")
            return .fingerprint(.zero)
        case "array":
            let values = try #require(value.arrayValue)
            return .array(try values.map { .text(try #require($0.stringValue)) })
        default:
            Issue.record("unknown dataset fixture type: \(type)")
            throw FixtureError.unknownType
        }
    }

    private enum FixtureError: Error { case unknownType }

    private func data(_ result: JSONValue) throws -> [String: JSONValue] {
        try #require(result.objectValue?["isError"] == .bool(false), "unexpected refusal: \(result)")
        // Exercise the actual JSON wire conversion too: nonfinite numbers become null.
        let wire = try JSONValue.parse(result.encoded())
        return try #require(wire.objectValue?["structuredContent"]?.objectValue?["data"]?.objectValue)
    }

    @Test func selectedDatasetQueryStatsAndVaultCSVMatchFixture() async throws {
        let entries = try cases()
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "dataset-value-text-parity")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner,
            identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        let datasetID = UUID()
        let names = try entries.map { try #require($0["id"]?.stringValue) }
        var row: [String: TypedValue] = [:]
        for (entry, name) in zip(entries, names) { row[name] = try typed(entry) }
        _ = try await kit.fileDataset(handle, DatasetFilingFrame(
            datasetID: datasetID,
            schema: DatasetSchema(columns: names.map { .init(name: $0, type: .text, nullable: true) }),
            rows: [row], columns: names.map { .init(name: $0, dataType: "TEXT") },
            sourceDescription: "typed value text fixture", room: "parity", addedBy: "parity", udcCode: "000"), now: pinnedCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle, environment: ["MOOTX01_VAULT": "1"])
        let args: JSONValue = .object(["dataset_id": .string(datasetID.uuidString.lowercased())])
        let query = try data(await dispatcher.dispatch(name: "moot_dataset_query", arguments: args))
        let rows = try #require(query["rows"]?.arrayValue)
        try #require(rows.count == 1)
        let actualRow = try #require(rows[0].objectValue)
        let stats = try #require(try data(await dispatcher.dispatch(name: "moot_dataset_stats", arguments: args))["stats"]?.objectValue)
        for (entry, name) in zip(entries, names) {
            let expected = try #require(entry["expected_json"])
            // JSON value equality does not pin float spelling or the sign of negative
            // zero: .double compares with IEEE ==, so -0.0 equals 0.0 here. The CSV and
            // S6 assertions pin those spellings.
            #expect(actualRow[name] == expected, "query \(name)")
            let column = try #require(stats[name]?.objectValue)
            // The same limit applies to the stats min and max below.
            #expect(column["min"] == expected, "stats min \(name)")
            #expect(column["max"] == expected, "stats max \(name)")
        }

        let vault = ScratchDirectory.active.appendingPathComponent("value-text-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: vault, withIntermediateDirectories: true)
        let launch = try data(await dispatcher.dispatch(name: "moot_vault_export", arguments: .object([
            "vaultPath": .string(vault.path), "scope": .string("believed-including-private"),
        ])))
        let jobID = try #require(launch["job_id"]?.stringValue)
        var finished = false
        for _ in 0..<500 {
            let job = try data(await dispatcher.dispatch(name: "moot_vault_job",
                arguments: .object(["job_id": .string(jobID)])))
            if job["status"] == .string("complete") { finished = true; break }
            try #require(job["status"] != .string("failed"), "export failed: \(job)")
            try await Task.sleep(for: .milliseconds(10))
        }
        try #require(finished, "vault export did not complete")
        let enumerator = try #require(FileManager.default.enumerator(at: vault, includingPropertiesForKeys: nil))
        let csvs = enumerator.compactMap { $0 as? URL }.filter { $0.pathExtension == "csv" }
        try #require(csvs.count == 1, "one dataset companion CSV expected")
        let csv = try String(contentsOf: csvs[0], encoding: .utf8)
        let lines = VaultTools.vaultSplitCSVLines(csv)
        try #require(lines.count == 2)
        let headers = VaultTools.vaultParseCSVRecord(lines[0])
        let cells = VaultTools.vaultParseCSVRecord(lines[1])
        try #require(headers == names && cells.count == names.count)
        for (entry, actual) in zip(entries, cells) {
            let expected = try #require(entry["expected_csv"]?.stringValue)
            #expect(Array(actual.utf8) == Array(expected.utf8), "CSV \(entry["id"]!)")
        }
    }

    @Test func s6CellsMatchFixture() throws {
        var checked = 0
        for entry in try cases() {
            let type = try #require(entry["type"]?.stringValue)
            let applicable = ["bool", "int", "bitmap", "text", "float"].contains(type)
            if !applicable {
                try #require(entry["expected_s6"] == nil, "S6 has no UUID/time/opaque cell type")
                continue
            }
            let expected = try #require(entry["expected_s6"]?.stringValue)
            checked += 1
            let cell: TabularCellValue
            switch try typed(entry) {
            case .bool(let value): cell = .bool(value)
            case .int(let value), .bitmap(let value): cell = .integer(value)
            case .float(let value): cell = .float(value)
            case .text(let value): cell = .text(value)
            default:
                Issue.record("S6 fixture must not invent UUID/time/opaque cell types")
                throw FixtureError.unknownType
            }
            #expect(Array(ResultComposer.s6EncodeCell(cell).utf8) == Array(expected.utf8),
                "S6 \(entry["id"]!)")
        }
        #expect(checked == 22, "nonempty exhaustive S6 inventory")
    }
}

import Foundation
import Testing
import ModelRuntimeKit
import FactExtractionKitTestSupport

@Suite struct ResidentGenerationReceiptTests {
    @Test(arguments: ["complete", "emptyPrefill", "emptyDecode"])
    func residentGenerationRun(scenario: String) throws {
        let record = ResidentBaseLoadRecord(kvMax: 16, prefillInputLength: 8, boundAdapterInputCount: 2,
            boundAdapter: "zero", advertisedMaximumInput: 8, assets: [
                ResidentBaseAsset(step: .prefill, path: "model/prefill", function: "prefill_b",
                    files: scenario == "emptyPrefill" ? [] : [.init(path: "model/prefill", sha256: "aaa", bytes: 1)]),
                ResidentBaseAsset(step: .decode, path: "model/decode", function: "decode_b",
                    files: scenario == "emptyDecode" ? [] : [
                        .init(path: "model/decode/model.mil", sha256: "bbb", bytes: 2),
                        .init(path: "model/decode/weights/weight.bin", sha256: "ccc", bytes: 3),
                    ]),
            ], runID: try #require(UUID(uuidString: "AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE")))
        if scenario != "complete" {
            #expect(throws: RuntimeFailure.assetMismatch) {
                try ResidentGenerationReceipt.run(record: record, adapterID: "a", port: "swift", peakBytes: 123, peakMethod: "phys_footprint")
            }
            return
        }
        let result = try ResidentGenerationReceipt.run(record: record, adapterID: "a", port: "swift",
            peakBytes: 123, peakMethod: "phys_footprint")
        let expected: [String: Any] = [
            "schema": "resident-generation-v2", "port": "swift", "run_id": "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee",
            "assets": [["step": "prefill", "path": "model/prefill", "files": [["path": "model/prefill", "sha256": "aaa"]]],
                       ["step": "decode", "path": "model/decode", "files": [
                        ["path": "model/decode/model.mil", "sha256": "bbb"],
                        ["path": "model/decode/weights/weight.bin", "sha256": "ccc"]]]],
            "adapter_id": "a", "peak_bytes": 123, "peak_method": "phys_footprint",
        ]
        #expect(try JSONSerialization.data(withJSONObject: result, options: .sortedKeys)
            == JSONSerialization.data(withJSONObject: expected, options: .sortedKeys))
    }

    @Test(arguments: ["none", "same", "duplicate", "otherPort", "otherSchema", "v1File", "foreignRun", "missingRunSchema"])
    func residentGenerationMerged(scenario: String) throws {
        let run: [String: Any] = ["schema": "resident-generation-v2", "port": "swift", "run_id": "d",
            "assets": [], "adapter_id": "a", "peak_bytes": 40, "peak_method": "phys_footprint"]
        let history: [[String: Any]] = [
            ["schema": "resident-generation-v2", "port": "swift", "run_id": "a", "peak_bytes": 10],
            ["schema": "resident-generation-v2", "port": "swift", "run_id": "b", "peak_bytes": 90],
            ["schema": "resident-generation-v2", "port": "swift", "run_id": "c", "peak_bytes": 30],
            ["schema": "resident-generation-v2", "port": "swift", "run_id": "d", "peak_bytes": 100],
        ]
        var previousRuns = scenario == "duplicate" ? history : Array(history.prefix(3))
        if scenario == "v1File" {
            previousRuns = [
                ["schema": "resident-generation-v1", "port": "swift", "run_id": "a", "peak_bytes": 10],
                ["schema": "resident-generation-v1", "port": "swift", "run_id": "b", "peak_bytes": 90],
                ["schema": "resident-generation-v1", "port": "swift", "run_id": "c", "peak_bytes": 30],
            ]
        }
        if scenario == "foreignRun" {
            previousRuns.append(["schema": "resident-generation-v2", "port": "rust", "run_id": "foreign", "peak_bytes": 999])
        }
        if scenario == "missingRunSchema" {
            previousRuns.append(["port": "swift", "run_id": "foreign", "peak_bytes": 999])
        }
        let previous: [String: Any]? = scenario == "none" ? nil : [
            "schema": scenario == "otherSchema" ? "other" : (scenario == "v1File" ? "resident-generation-v1" : "resident-generation-v2"),
            "port": scenario == "otherPort" ? "rust" : "swift",
            "runs": previousRuns,
        ]
        let result = ResidentGenerationReceipt.merged(previous: previous, run: run)
        #expect(Set(result.keys) == Set(["schema", "port", "run_id", "assets", "adapter_id", "peak_bytes", "peak_method", "runs", "summary"]))
        #expect(result["schema"] as? String == "resident-generation-v2")
        #expect(result["port"] as? String == "swift")
        #expect(result["run_id"] as? String == "d")
        #expect(result["adapter_id"] as? String == "a")
        #expect(result["peak_bytes"] as? Int == 40)
        #expect(result["peak_method"] as? String == "phys_footprint")
        let runs = try #require(result["runs"] as? [[String: Any]])
        let summary = try #require(result["summary"] as? [String: Any])
        let keepsHistory = ["same", "duplicate", "foreignRun", "missingRunSchema"].contains(scenario)
        #expect(runs.compactMap { $0["run_id"] as? String } == (keepsHistory ? ["b", "c", "d"] : ["d"]))
        #expect(summary["runs"] as? Int == (keepsHistory ? 3 : 1))
        #expect(summary["peak_bytes_max"] as? Int == (keepsHistory ? 90 : 40))
        #expect(summary["peak_method"] as? String == "phys_footprint")
        #expect(summary["run_ids"] as? [String] == (keepsHistory ? ["b", "c", "d"] : ["d"]))
        #expect(summary["complete"] as? Bool == keepsHistory)
    }
}

import Foundation
import Testing
import ModelRuntimeKit
import ModelRuntimeKitTestSupport
import FactExtractionKitTestSupport

@Suite struct ResidentBaseLoadPathTests {
    @Test(arguments: ["complete", "emptyPrefill", "emptyDecode"])
    func residentRunReceiptsPairRunAndPaths(scenario: String) throws {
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
        let manifest = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest())
        let destination = URL(fileURLWithPath: "/tmp/x/moot-resident-generation-swift.json")
        if scenario != "complete" {
            #expect(throws: RuntimeFailure.assetMismatch) {
                try ResidentRunReceipts.build(record: record, manifest: manifest, adapterID: "a", port: "swift",
                    peakBytes: 123, peakMethod: .physFootprint, destination: destination, previous: nil)
            }
            return
        }
        let result = try ResidentRunReceipts.build(record: record, manifest: manifest, adapterID: "a", port: "swift",
            peakBytes: 123, peakMethod: .physFootprint, destination: destination, previous: nil)
        #expect(result.generationURL == destination)
        #expect(result.loadURL.path == "/tmp/x/moot-resident-base-load-swift-aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee.json")
        #expect(result.loadURL != result.generationURL)
        #expect(result.load["run_id"] as? String == "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee")
        #expect(result.generation["run_id"] as? String == "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee")
        #expect(result.load["schema"] as? String == "resident-base-load-v3")
        #expect(result.generation["adapter_id"] as? String == "a")
        let loadAssets = try #require(result.load["assets"] as? [[String: Any]])
        let generationAssets = try #require(result.generation["assets"] as? [[String: Any]])
        let expected: [[String: Any]] = [
            ["step": "prefill", "path": "model/prefill", "files": [["path": "model/prefill", "sha256": "aaa"]]],
            ["step": "decode", "path": "model/decode", "files": [
                ["path": "model/decode/model.mil", "sha256": "bbb"],
                ["path": "model/decode/weights/weight.bin", "sha256": "ccc"]]],
        ]
        #expect(loadAssets.count == 2)
        #expect(try JSONSerialization.data(withJSONObject: generationAssets, options: .sortedKeys)
            == JSONSerialization.data(withJSONObject: expected, options: .sortedKeys))
        for (load, generation) in zip(loadAssets, generationAssets) {
            for key in ["step", "path", "files"] {
                let loadValue = try #require(load[key])
                let generationValue = try #require(generation[key])
                #expect(try JSONSerialization.data(withJSONObject: [loadValue], options: .sortedKeys)
                    == JSONSerialization.data(withJSONObject: [generationValue], options: .sortedKeys))
            }
        }
    }
}

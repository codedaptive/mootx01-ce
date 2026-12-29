import Foundation
import Testing
import ModelRuntimeKit
import ModelRuntimeKitTestSupport
import FactExtractionKitTestSupport

@Suite struct ResidentBaseLoadFileIntegrationTests {
    @Test func residentRunReceiptsDoNotOverwrite() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("resident-receipts-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let package = root.appendingPathComponent("package")
        let receipts = root.appendingPathComponent("receipts")
        try FileManager.default.createDirectory(at: package, withIntermediateDirectories: true)
        try FileManager.default.createDirectory(at: receipts, withIntermediateDirectories: true)
        let destination = receipts.appendingPathComponent("moot-resident-generation-swift.json")
        let environment = ["MOOT_LORA_RECEIPT_PATH": destination.path]
        let manifest = try LoRABaseManifest(data: LoRAFixtureWriter.baseManifest())
        let runA = try #require(UUID(uuidString: "AAAAAAAA-BBBB-CCCC-DDDD-EEEEEEEEEEEE"))
        let runB = try #require(UUID(uuidString: "11111111-2222-3333-4444-555555555555"))
        let assets = [
            ResidentBaseAsset(step: .prefill, path: "model/prefill", function: "prefill_b",
                files: [.init(path: "model/prefill", sha256: "aaa", bytes: 1)]),
            ResidentBaseAsset(step: .decode, path: "model/decode", function: "decode_b", files: [
                .init(path: "model/decode/model.mil", sha256: "bbb", bytes: 2),
                .init(path: "model/decode/weights/weight.bin", sha256: "ccc", bytes: 3),
            ]),
        ]
        let recordA = ResidentBaseLoadRecord(kvMax: 16, prefillInputLength: 8, boundAdapterInputCount: 2,
            boundAdapter: "zero", advertisedMaximumInput: 8, assets: assets, runID: runA)
        let recordB = ResidentBaseLoadRecord(kvMax: 16, prefillInputLength: 8, boundAdapterInputCount: 2,
            boundAdapter: "zero", advertisedMaximumInput: 8, assets: assets, runID: runB)
        let first = try ResidentRunReceipts.write(record: recordA, manifest: manifest, adapterID: "a", port: "swift",
            peakBytes: 123, peakMethod: .physFootprint, environment: environment, temporaryDirectory: receipts, outside: package)
        let second = try ResidentRunReceipts.write(record: recordB, manifest: manifest, adapterID: "a", port: "swift",
            peakBytes: 456, peakMethod: .physFootprint, environment: environment, temporaryDirectory: receipts, outside: package)
        #expect(first.loadURL != destination)
        #expect(second.loadURL != destination)
        #expect(first.loadURL != second.loadURL)
        #expect(FileManager.default.fileExists(atPath: first.loadURL.path))
        #expect(FileManager.default.fileExists(atPath: second.loadURL.path))
        let firstLoad = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: first.loadURL)) as? [String: Any])
        let secondLoad = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: second.loadURL)) as? [String: Any])
        #expect(firstLoad["run_id"] as? String == "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee")
        #expect(secondLoad["run_id"] as? String == "11111111-2222-3333-4444-555555555555")
        let generation = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: destination)) as? [String: Any])
        #expect(generation["schema"] as? String == "resident-generation-v2")
        let summary = try #require(generation["summary"] as? [String: Any])
        #expect(summary["runs"] as? Int == 2)
        #expect(summary["run_ids"] as? [String] == ["aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee", "11111111-2222-3333-4444-555555555555"])
    }
}

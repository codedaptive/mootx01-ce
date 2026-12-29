import Foundation
import ModelRuntimeKit
import ModelRuntimeKitTestSupport
import Testing

@Suite("Resident base load receipt")
struct ResidentBaseLoadReceiptTests {
    @Test func residentBaseLoadRecord() throws {
        let record = ResidentBaseLoadRecord(kvMax: 8192, prefillInputLength: 1024, boundAdapterInputCount: 3,
            boundAdapter: "zero", advertisedMaximumInput: 2048, assets: [
                ResidentBaseAsset(step: .prefill, path: "model.aimodel", function: "prefill_b", files: [
                    .init(path: "model.aimodel/model.mil", sha256: "model-digest", bytes: 12),
                    .init(path: "model.aimodel/weights/w.bin", sha256: "weights-digest", bytes: 34),
                ]),
                ResidentBaseAsset(step: .decode, path: "graph.onnx", function: nil, files: [
                    .init(path: "graph.onnx", sha256: "graph-digest", bytes: 56),
                ]),
            ], runID: try #require(UUID(uuidString: "ABCDEF01-2345-4678-9ABC-DEF012345678")))
        let receipt = try ResidentBaseLoadReceipt.record(port: "fixture", loadRecord: record, adapterInputs: 5,
            checkpointSHA256: "checkpoint", peakBytes: 5000000000, peakMethod: .physFootprint)
        let expected: [String: Any] = [
            "schema": "resident-base-load-v3", "port": "fixture", "kv_max": 8192, "prefill_input_length": 1024,
            "bound_adapter_input_count": 3, "adapter_inputs": 5, "bound_adapter": "zero",
            "advertised_maximum_input": 2048, "checkpoint_sha256": "checkpoint", "declared_precision": "fp16",
            "assets": [
                ["step": "prefill", "path": "model.aimodel", "function": "prefill_b", "files": [
                    ["path": "model.aimodel/model.mil", "sha256": "model-digest"],
                    ["path": "model.aimodel/weights/w.bin", "sha256": "weights-digest"],
                ]],
                ["step": "decode", "path": "graph.onnx", "files": [["path": "graph.onnx", "sha256": "graph-digest"]]],
            ],
            "run_id": "abcdef01-2345-4678-9abc-def012345678", "peak_bytes": 5000000000, "peak_method": "phys_footprint",
        ]
        let actual = try JSONSerialization.data(withJSONObject: receipt, options: .sortedKeys)
        let expectedData = try JSONSerialization.data(withJSONObject: expected, options: .sortedKeys)
        #expect(actual == expectedData)
    }

    @Test func residentBaseLoadRecordRefusesEmptyFiles() throws {
        let record = ResidentBaseLoadRecord(kvMax: 8192, prefillInputLength: 1024, boundAdapterInputCount: 3,
            boundAdapter: "zero", advertisedMaximumInput: 2048, assets: [
                ResidentBaseAsset(step: .prefill, path: "first", function: "prefill_b", files: [
                    .init(path: "first", sha256: "digest", bytes: 12),
                ]),
                ResidentBaseAsset(step: .decode, path: "second", function: nil, files: []),
            ], runID: try #require(UUID(uuidString: "ABCDEF01-2345-4678-9ABC-DEF012345678")))
        #expect(throws: RuntimeFailure.assetMismatch) {
            try ResidentBaseLoadReceipt.record(port: "fixture", loadRecord: record, adapterInputs: 5,
                checkpointSHA256: "checkpoint", peakBytes: 5000000000, peakMethod: .physFootprint)
        }
    }
}

import Foundation
import Testing
@testable import ModelRuntimeKit

/// The measured-peak receipt beside a model and the reading rules every
/// receipt shares. Rust twins: `model_runtime_kit::export_receipt` tests.
@Suite struct ModelPackageReceiptTests {
    @Test("a member or judge receipt reads its measured peak")
    func receiptReadsItsPeak() throws {
        let receipt = try ModelPackageReceipt(data: Data(#"{"schema_version":1,"measured_peak_bytes":517996544,"runs":3,"method":"m"}"#.utf8))
        #expect(receipt.measuredPeakBytes == 517_996_544)
        for (text, reason) in [(#"{"schema_version":2,"measured_peak_bytes":1}"#, "schema is unsupported"),
                               (#"{"schema_version":1}"#, "holds an empty or nonpositive value"),
                               (#"{"schema_version":1,"measured_peak_bytes":0}"#, "holds an empty or nonpositive value"),
                               (#"{"schema_version":1,"measured_peak_bytes":1.0}"#, "holds an empty or nonpositive value"),
                               (#"{"schema_version":1,"measured_peak_bytes":-1}"#, "holds an empty or nonpositive value"),
                               (#"{"schema_version":1,"measured_peak_bytes":9223372036854775808}"#, "holds an empty or nonpositive value"),
                               (#"{"schema_version":1,"measured_peak_bytes":18446744073709551616}"#, "holds an empty or nonpositive value"),
                               ("[1]", "does not parse")] {
            #expect(throws: ModelPackageReceiptError.invalid("model package receipt \(reason)")) {
                try ModelPackageReceipt(data: Data(text.utf8))
            }
        }
        // A repeated key keeps its first value, as the Rust twin reads it.
        #expect(try ModelPackageReceipt(data: Data(#"{"schema_version":1,"measured_peak_bytes":7,"measured_peak_bytes":9}"#.utf8))
            .measuredPeakBytes == 7)
    }

    @Test("a model asset's receipt sits beside it, named for it")
    func receiptBesideAnAsset() {
        #expect(ModelPackageReceipt.url(beside: URL(fileURLWithPath: "/m/llmlingua2-mbert/mbert-w8.aimodel", isDirectory: true))?.path
            == "/m/llmlingua2-mbert/mbert-w8.aimodel.export-receipt.json")
        #expect(ModelPackageReceipt.url(beside: URL(fileURLWithPath: "/m/gliclass-hf/model.safetensors"))?.path
            == "/m/gliclass-hf/model.safetensors.export-receipt.json")
        // No file name, a relative path, or a `.` / `..` component: no location.
        #expect(ModelPackageReceipt.url(beside: URL(fileURLWithPath: "/")) == nil)
        for path in ["/m/x/..", "/m/../x", "/m/./x", "m/x"] {
            #expect(ModelPackageReceipt.url(beside: URL(fileURLWithPath: path)) == nil, "\(path)")
        }
    }

    @Test("receipt name beside an asset name", arguments: [
        ("model.onnx", "model.onnx.export-receipt.json"),
        ("mbert-w8.aimodel", "mbert-w8.aimodel.export-receipt.json"),
    ])
    func receiptNameBesideAnAssetName(asset: String, expected: String) {
        #expect(ModelReceiptFile.name(beside: asset) == expected)
    }

    @Test("a receipt in a directory reads through readBytes", arguments: [
        ("absent", nil, .unavailable("export receipt is missing beside the model"), "export receipt is missing beside the model"),
        ("directory", nil, .tampered("export receipt is not a regular file within the size bound"), "export receipt is not a regular file within the size bound"),
        ("invalid", nil, .invalid("model package receipt does not parse"), "model package receipt does not parse"),
        ("valid", 7, nil, nil),
    ] as [(String, Int64?, ModelPackageReceiptError?, String?)])
    func receiptInDirectoryReadsThroughReadBytes(caseName: String, peak: Int64?, expected: ModelPackageReceiptError?, message: String?) throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("receipt-directory-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let receipt = ModelPackageReceipt.url(in: root)
        #expect(receipt.lastPathComponent == "export-receipt.json")
        switch caseName {
        case "directory":
            try FileManager.default.createDirectory(at: receipt, withIntermediateDirectories: false)
        case "invalid":
            try Data("not json".utf8).write(to: receipt)
        case "valid":
            try Data(#"{"schema_version":1,"measured_peak_bytes":7}"#.utf8).write(to: receipt)
        default: break
        }
        do {
            let result = try ModelPackageReceipt(in: root)
            #expect(expected == nil)
            #expect(result.measuredPeakBytes == peak)
        } catch let error as ModelPackageReceiptError {
            #expect(error == expected)
            #expect("\(error)" == message)
        }
    }

    @Test("strict spelling refuses what serde refuses", arguments: [
        (Data(#"{"schema_version":1}"#.utf8), true),
        (Data(#"{"note":"a,}","schema_version":1}"#.utf8), true),
        (Data([0xEF, 0xBB, 0xBF]) + Data(#"{"schema_version":1}"#.utf8), false),
        (#"{"schema_version":1}"#.data(using: .utf16LittleEndian)!, false),
        (Data(#"{"schema_version":1,}"#.utf8), false),
        (Data(#"{"a":[1,]}"#.utf8), false),
        (Data("[1]".utf8), false),
        (Data("not json".utf8), false),
    ])
    func strictSpelling(data: Data, accepted: Bool) {
        #expect(ModelReceiptFile.hasStrictSpelling(data) == accepted)
    }

    @Test("an integer is a JSON integer literal within Int64", arguments: [
        ("1024", 1024), ("-1", -1), ("9223372036854775807", Int64.max),
        ("1024.5", nil), ("1024.0", nil), ("1e3", nil), (#""1024""#, nil), ("true", nil),
        ("9223372036854775808", nil), ("18446744073709551616", nil),
    ] as [(String, Int64?)])
    func jsonInteger(literal: String, expected: Int64?) throws {
        let object = try #require(try JSONSerialization.jsonObject(with: Data(#"{"n":\#(literal)}"#.utf8)) as? [String: Any])
        #expect(ModelReceiptFile.jsonInteger(object["n"]) == expected)
    }
}

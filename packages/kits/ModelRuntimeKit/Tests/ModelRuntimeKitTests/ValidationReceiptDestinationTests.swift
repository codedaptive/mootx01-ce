import Foundation
import ModelRuntimeKitTestSupport
import Testing

@Suite("Validation receipt destination")
struct ValidationReceiptDestinationTests {
    @Test(arguments: [
        ([:], "MOOT_LORA_RECEIPT_PATH", "/scratch/default.json"),
        (["MOOT_LORA_RECEIPT_PATH": ""], "MOOT_LORA_RECEIPT_PATH", "/scratch/default.json"),
        (["MOOT_LORA_RECEIPT_PATH": "/reports/load.json"], "MOOT_LORA_RECEIPT_PATH", "/reports/load.json"),
        (["MOOT_LORA_RECEIPT_PATH": "/reports/load.json"], "MOOT_LORA_DESCRIPTOR_EVIDENCE_PATH", "/scratch/default.json"),
        (["MOOT_LORA_DESCRIPTOR_EVIDENCE_PATH": "/reports/descriptors.json"],
         "MOOT_LORA_DESCRIPTOR_EVIDENCE_PATH", "/reports/descriptors.json"),
    ])
    func destination(_ environment: [String: String], _ variable: String, _ expected: String) {
        let url = ValidationReceipt.destination(environment: environment,
            temporaryDirectory: URL(fileURLWithPath: "/scratch", isDirectory: true), defaultName: "default.json",
            variable: variable)
        #expect(url.path == expected)
    }
}

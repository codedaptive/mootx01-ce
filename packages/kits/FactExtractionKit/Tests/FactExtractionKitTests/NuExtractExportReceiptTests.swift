import Foundation
import Testing
import FactExtractionKit
import ModelRuntimeKit
@testable import FactExtractionKitProviders

struct NuExtractExportReceiptTests {
    @Test("A complete receipt reads its shape, peak and precision; unknown keys are ignored")
    func completeReceipt() throws {
        let receipt = try NuExtractExportReceipt(data: Data(
            #"{"schema_version":1,"precision":"q4","prefill_tokens":1024,"measured_peak_bytes":1095761920,"bits":4}"#.utf8))
        #expect(receipt.precision == "q4" && receipt.prefillTokens == 1024 && receipt.measuredPeakBytes == 1_095_761_920)
        let candle = try NuExtractExportReceipt(data: Data(
            #"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":900000000}"#.utf8))
        #expect(candle.precision == nil)
    }

    @Test("A receipt missing a value, at another schema, or out of range is refused")
    func invalidReceipts() throws {
        for bad in [#"{"schema_version":2,"prefill_tokens":1024,"measured_peak_bytes":1}"#,
                    #"{"schema_version":1,"measured_peak_bytes":1}"#,
                    #"{"schema_version":1,"prefill_tokens":1024}"#,
                    #"{"schema_version":1,"prefill_tokens":0,"measured_peak_bytes":1}"#,
                    #"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":0}"#,
                    #"{"schema_version":1,"prefill_tokens":-1,"measured_peak_bytes":1}"#,
                    #"{"schema_version":1,"prefill_tokens":1024.5,"measured_peak_bytes":1}"#,
                    #"{"schema_version":1,"prefill_tokens":"1024","measured_peak_bytes":1}"#,
                    #"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":9223372036854775808}"#,
                    #"{"schema_version":1,"precision":"","prefill_tokens":1024,"measured_peak_bytes":1}"#,
                    #"{"schema_version":1,"precision":4,"prefill_tokens":1024,"measured_peak_bytes":1}"#,
                    #"{"schema_version":1,"prefill_tokens":1024.0,"measured_peak_bytes":1}"#,
                    #"{"schema_version":1,"prefill_tokens":1e3,"measured_peak_bytes":1}"#,
                    #"{"schema_version":1.0,"prefill_tokens":1024,"measured_peak_bytes":1}"#,
                    #"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1.0e9}"#,
                    #"{"schema_version":1,"prefill_tokens":true,"measured_peak_bytes":1}"#,
                    "[1]",
                    #"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1,}"#,
                    "not json"] {
            #expect(throws: FactExtractionError.self, "\(bad)") { try NuExtractExportReceipt(data: Data(bad.utf8)) }
        }
        // The spellings serde refuses: a byte-order mark and UTF-16.
        let valid = #"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1}"#
        for bytes in [Data([0xEF, 0xBB, 0xBF]) + Data(valid.utf8), valid.data(using: .utf16LittleEndian)!] {
            #expect(throws: FactExtractionError.self) { try NuExtractExportReceipt(data: bytes) }
        }
        // A comma inside a string is not a trailing comma.
        #expect(try NuExtractExportReceipt(data: Data(
            #"{"note":"a,}","schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1}"#.utf8)).prefillTokens == 1024)
    }

    @Test("A weights ID is read when well formed and refused when not, as in the Rust twin")
    func weightsID() throws {
        let id = "tiny-entry/q4-s42/best@8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac"
        let receipt = try NuExtractExportReceipt(data: Data(
            #"{"schema_version":1,"weights_id":"\#(id)","prefill_tokens":1024,"measured_peak_bytes":7}"#.utf8))
        #expect(receipt.weightsID == id)
        for bad in [#""best""#, #""best@abc""#, "7", #""""#] {
            #expect(throws: FactExtractionError.self, "\(bad)") {
                try NuExtractExportReceipt(data: Data(
                    #"{"schema_version":1,"weights_id":\#(bad),"prefill_tokens":1024,"measured_peak_bytes":7}"#.utf8))
            }
        }
    }

    @Test("A repeated key keeps its first value, as in the Rust twin")
    func repeatedKeyKeepsTheFirst() throws {
        let receipt = try NuExtractExportReceipt(data: Data(
            #"{"schema_version":1,"prefill_tokens":512,"prefill_tokens":1024,"measured_peak_bytes":7}"#.utf8))
        #expect(receipt.prefillTokens == 512)
    }

    @Test("A symlinked or oversized receipt is refused unread")
    func symlinkedOrOversizedReceiptIsRefused() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("receipt-bounds-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let asset = root.appendingPathComponent("tiny.aimodel", isDirectory: true)
        let target = root.appendingPathComponent("target.json")
        try Data(#"{"schema_version":1,"prefill_tokens":512,"measured_peak_bytes":7}"#.utf8).write(to: target)
        let receipt = root.appendingPathComponent(NuExtractExportReceipt.fileName)
        try FileManager.default.createSymbolicLink(at: receipt, withDestinationURL: target)
        #expect(throws: FactExtractionError.invalidRequest("NuExtract receipt tampered: export receipt is not a regular file within the size bound")) { try NuExtractExportReceipt(beside: asset) }
        try FileManager.default.removeItem(at: receipt)
        try Data(repeating: 0x20, count: ModelReceiptFile.maximumBytes + 1).write(to: receipt)
        #expect(throws: FactExtractionError.invalidRequest("NuExtract receipt tampered: export receipt is not a regular file within the size bound")) { try NuExtractExportReceipt(beside: asset) }
    }

    @Test("The receipt is read beside the engine file, and its absence is unavailable")
    func receiptBesideTheEngine() throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("receipt-\(UUID().uuidString)")
        let asset = root.appendingPathComponent("tiny.aimodel", isDirectory: true)
        try FileManager.default.createDirectory(at: asset, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        #expect(NuExtractExportReceipt.url(beside: asset).path == root.appendingPathComponent("export-receipt.json").path)
        do {
            _ = try NuExtractExportReceipt(beside: asset)
            Issue.record("a missing receipt must not read")
        } catch FactExtractionError.unavailable {}
        try Data(#"{"schema_version":1,"prefill_tokens":512,"measured_peak_bytes":7}"#.utf8)
            .write(to: root.appendingPathComponent("export-receipt.json"))
        #expect(try NuExtractExportReceipt(beside: asset).prefillTokens == 512)
    }
}

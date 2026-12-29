import CryptoKit
import Darwin
import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import Testing

@Suite struct FactJudgeReceiptAtLoadTests {
    // Rust twin: `model_judge_receipt_charge::a_model_judge_with_a_receipt_present_at_load_is_charged_its_receipt_peak`.
    @Test("a model judge with a receipt present at load is charged its receipt peak", arguments: [
        ("unreadable", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, true, Result<Int64?, RuntimeFailure>.success(nil)),
        ("unpinned unreadable", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, false, .success(nil)),
        ("directory", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, true, .failure(.unsupportedPackage)),
        ("fifo", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, true, .failure(.unsupportedPackage)),
        ("symlinked", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, true, .failure(.unsupportedPackage)),
        ("dangling receipt link", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, true, .failure(.unsupportedPackage)),
        ("unpinned with a peak", #"{"schema_version":1,"measured_peak_bytes":1000000000}"#, false, .success(1_000_000_000)),
        ("unpinned unparsable", "not json", false, .success(nil)),
        ("unpinned oversized", String(repeating: " ", count: ModelReceiptFile.maximumBytes + 1), false, .failure(.unsupportedPackage)),
    ])
    func aModelJudgeWithAReceiptPresentAtLoadIsChargedItsReceiptPeak(
        _ name: String, receipt: String, pinned: Bool, expected: Result<Int64?, RuntimeFailure>
    ) throws {
        let pins = pinned ? ["export-receipt.json": receipt] : [:]
        let root = try CrossEncoderJudgeV2Package.writePackage(CrossEncoderJudgeV2Package.fp16Manifest(pinning: pins), extraFiles: pins)
        let receiptURL = root.appendingPathComponent("export-receipt.json")
        let copyURL = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer {
            if name == "unreadable" || name == "unpinned unreadable" {
                try? FileManager.default.setAttributes([.posixPermissions: 0o644], ofItemAtPath: receiptURL.path)
            }
            try? FileManager.default.removeItem(at: copyURL)
            try? FileManager.default.removeItem(at: root)
        }
        if !pinned { try Data(receipt.utf8).write(to: receiptURL) }
        switch name {
        case "unreadable", "unpinned unreadable":
            try FileManager.default.setAttributes([.posixPermissions: 0], ofItemAtPath: receiptURL.path)
        case "directory":
            try FileManager.default.removeItem(at: receiptURL)
            try FileManager.default.createDirectory(at: receiptURL, withIntermediateDirectories: false)
        case "fifo":
            try FileManager.default.removeItem(at: receiptURL)
            try #require(mkfifo(receiptURL.path, 0o644) == 0)
        case "symlinked":
            try FileManager.default.moveItem(at: receiptURL, to: copyURL)
            try FileManager.default.createSymbolicLink(at: receiptURL, withDestinationURL: copyURL)
        case "dangling receipt link":
            try FileManager.default.removeItem(at: receiptURL)
            try FileManager.default.createSymbolicLink(at: receiptURL, withDestinationURL: copyURL)
        default:
            break
        }
        let package = try #require(try? FactJudgePackage(directory: root, templateSHA256: CrossEncoderJudgeV2Package.digest))
        do {
            let descriptor = try FactJudgeRuntime.descriptor(package: package)
            let got: Result<Int64?, RuntimeFailure> = .success(
                descriptor.estimatedPeakBytes == descriptor.installedBytes ? nil : descriptor.estimatedPeakBytes)
            #expect(got == expected, "\(name)")
            let asset = descriptor.assets.first { $0.name == "judge/export-receipt.json" }
            if name == "unpinned unreadable" {
                #expect(asset == nil)
            } else {
                let hash = SHA256.hash(data: Data(receipt.utf8)).map { String(format: "%02x", $0) }.joined()
                #expect(asset?.sha256 == hash)
            }
        } catch let failure as RuntimeFailure {
            #expect(Result<Int64?, RuntimeFailure>.failure(failure) == expected, "\(name)")
        }
    }
}

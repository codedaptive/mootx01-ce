import FactExtractionKit
import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import Testing

private let weightsID = "tiny-entry/q4-s42/best@8bb38b85313bb46a1d96648fbb6dfcb109d0e96780d9bf4f2894fea10fab9aac"
private let fixtureReceipt = #"{"schema_version":1,"precision":"q8","prefill_tokens":64,"measured_peak_bytes":4096}"#

enum ReadOutcome: Sendable, Equatable {
    case read(bytes: Data, prefillTokens: Int?, measuredPeakBytes: Int64?)
    case none
    case invalidRequest(String)
}

struct NuExtractReceiptFieldsTests {
    @Test("each receipt field reads on its own, nil when absent or invalid, all nil when the receipt does not parse",
          arguments: [
        (#"{"schema_version":1,"precision":"q4","weights_id":"\#(weightsID)","prefill_tokens":1024,"measured_peak_bytes":1095761920,"bits":4}"#,
         String?.some(weightsID), Int?.some(1024), Int64?.some(1_095_761_920)),
        (#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":900000000}"#, nil, 1024, 900_000_000),
        (#"{"schema_version":2,"precision":"q4","prefill_tokens":1024,"measured_peak_bytes":1}"#, nil, nil, nil),
        (#"{"schema_version":1.0,"prefill_tokens":1024,"measured_peak_bytes":1}"#, nil, nil, nil),
        ("[1]", nil, nil, nil),
        (#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1,}"#, nil, nil, nil),
        ("not json", nil, nil, nil),
        (#"{"note":"a,}","schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1}"#, nil, 1024, 1),
        (#"{"schema_version":1,"precision":4,"prefill_tokens":1024,"measured_peak_bytes":1}"#, nil, 1024, 1),
        (#"{"schema_version":1,"precision":"q8","prefill_tokens":64}"#, nil, 64, nil),
        (#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":0}"#, nil, 1024, nil),
        (#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":9223372036854775808}"#, nil, 1024, nil),
        (#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1.0e9}"#, nil, 1024, nil),
        (#"{"schema_version":1,"measured_peak_bytes":1}"#, nil, nil, 1),
        (#"{"schema_version":1,"prefill_tokens":0,"measured_peak_bytes":1}"#, nil, nil, 1),
        (#"{"schema_version":1,"prefill_tokens":-1,"measured_peak_bytes":1}"#, nil, nil, 1),
        (#"{"schema_version":1,"prefill_tokens":1024.5,"measured_peak_bytes":1}"#, nil, nil, 1),
        (#"{"schema_version":1,"prefill_tokens":"1024","measured_peak_bytes":1}"#, nil, nil, 1),
        (#"{"schema_version":1,"prefill_tokens":1024.0,"measured_peak_bytes":1}"#, nil, nil, 1),
        (#"{"schema_version":1,"prefill_tokens":1e3,"measured_peak_bytes":1}"#, nil, nil, 1),
        (#"{"schema_version":1,"prefill_tokens":true,"measured_peak_bytes":1}"#, nil, nil, 1),
        (#"{"schema_version":1,"prefill_tokens":9223372036854775808,"measured_peak_bytes":1}"#, nil, nil, 1),
        (#"{"schema_version":1,"weights_id":"best","prefill_tokens":1024,"measured_peak_bytes":7}"#, nil, 1024, 7),
        (#"{"schema_version":1,"weights_id":"best@abc","prefill_tokens":1024,"measured_peak_bytes":7}"#, nil, 1024, 7),
        (#"{"schema_version":1,"weights_id":7,"prefill_tokens":1024,"measured_peak_bytes":7}"#, nil, 1024, 7),
        (#"{"schema_version":1,"weights_id":"","prefill_tokens":1024,"measured_peak_bytes":7}"#, nil, 1024, 7),
        (#"{"schema_version":1,"prefill_tokens":512,"prefill_tokens":1024,"measured_peak_bytes":7}"#, nil, 512, 7),
    ])
    func readsEachFieldOnItsOwn(text: String, weightsID: String?, prefill: Int?, peak: Int64?) {
        let fields = NuExtractReceiptFields(data: Data(text.utf8))
        #expect(fields.weightsID == weightsID)
        #expect(fields.prefillTokens == prefill && fields.measuredPeakBytes == peak)
    }

    @Test("a byte-order mark or UTF-16 reads as no fields", arguments: [
        (Data(#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1}"#.utf8), Int?.some(1024)),
        (Data([0xEF, 0xBB, 0xBF]) + Data(#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1}"#.utf8), nil),
        (#"{"schema_version":1,"prefill_tokens":1024,"measured_peak_bytes":1}"#.data(using: .utf16LittleEndian)!, nil),
    ])
    func strictSpellingOrNoFields(bytes: Data, prefill: Int?) {
        #expect(NuExtractReceiptFields(data: bytes).prefillTokens == prefill)
    }

    @Test("read(at:) returns the file's bytes and fields, nil when missing or unreadable, refuses a non-file", arguments: [
        (ListedReceiptCase.intact, ReadOutcome.read(bytes: Data(fixtureReceipt.utf8), prefillTokens: 64, measuredPeakBytes: 4096)),
        (.deleted, .none), (.unreadable, .none), (.symlinked, .invalidRequest(tamperedReason)), (.directory, .invalidRequest(tamperedReason)),
    ])
    func readReturnsTheBytesAndFields(_ row: ListedReceiptCase, expected: ReadOutcome) throws {
        let root = try tinyRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        _ = try tinyFixture(at: root, receipt: fixtureReceipt)
        let receiptURL = try arrange(row, in: root)
        defer { if row == .unreadable { restorePermissions(receiptURL) } }
        let got: ReadOutcome
        do {
            got = try NuExtractReceiptFields.read(at: receiptURL).map {
                .read(bytes: $0.bytes, prefillTokens: $0.fields.prefillTokens, measuredPeakBytes: $0.fields.measuredPeakBytes)
            } ?? .none
        } catch FactExtractionError.invalidRequest(let reason) { got = .invalidRequest(reason) }
        #expect(got == expected)
    }

    @Test("listed(in:) reads the listed receipt, loads without one, and refuses only tampering", arguments: [
        (ListedReceiptCase.intact, ListedReceiptOutcome.read(prefillTokens: 64, measuredPeakBytes: 4096)),
        (.noPeak, .read(prefillTokens: 64, measuredPeakBytes: nil)),
        (.unlisted, .none), (.deleted, .none), (.unreadable, .none),
        (.changed, .refused(.assetMismatch)),
        (.otherSchema, .read(prefillTokens: nil, measuredPeakBytes: nil)),
        (.symlinked, .refused(.unsupportedPackage)), (.directory, .refused(.unsupportedPackage)),
    ])
    func listedReceipt(_ row: ListedReceiptCase, expected: ListedReceiptOutcome) throws {
        let root = try tinyRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        var assets = switch row {
        case .noPeak: try tinyFixture(at: root, receipt: #"{"schema_version":1,"precision":"q8","prefill_tokens":64}"#)
        case .otherSchema:
            try tinyFixture(at: root, receipt: #"{"schema_version":2,"precision":"q8","prefill_tokens":64,"measured_peak_bytes":4096}"#)
        default: try tinyFixture(at: root)
        }
        let receiptURL = try arrange(row, in: root)
        defer { if row == .unreadable { restorePermissions(receiptURL) } }
        if row == .unlisted { assets.removeAll { $0.name == "export-receipt.json" } }
        let got: ListedReceiptOutcome
        do {
            if let listed = try NuExtractReceiptFields.listed(in: tinyDescriptor(assets)) {
                #expect(listed.url.path == receiptURL.path)
                got = .read(prefillTokens: listed.fields.prefillTokens, measuredPeakBytes: listed.fields.measuredPeakBytes)
            } else {
                got = .none
            }
        } catch let failure as RuntimeFailure { got = .refused(failure) }
        #expect(got == expected)
    }
}

private let tamperedReason = "NuExtract receipt tampered: export receipt is not a regular file within the size bound"

private func arrange(_ row: ListedReceiptCase, in root: URL) throws -> URL {
    let receiptURL = root.appendingPathComponent("export-receipt.json")
    switch row {
    case .deleted: try FileManager.default.removeItem(at: receiptURL)
    case .unreadable: try FileManager.default.setAttributes([.posixPermissions: 0], ofItemAtPath: receiptURL.path)
    case .changed:
        try Data(#"{"schema_version":1,"prefill_tokens":128,"measured_peak_bytes":4096}"#.utf8).write(to: receiptURL)
    case .symlinked:
        let target = root.appendingPathComponent("receipt-target.json")
        try FileManager.default.moveItem(at: receiptURL, to: target)
        try FileManager.default.createSymbolicLink(at: receiptURL, withDestinationURL: target)
    case .directory:
        try FileManager.default.removeItem(at: receiptURL)
        try FileManager.default.createDirectory(at: receiptURL, withIntermediateDirectories: false)
    case .intact, .noPeak, .unlisted, .otherSchema: break
    }
    return receiptURL
}

private func restorePermissions(_ url: URL) {
    try? FileManager.default.setAttributes([.posixPermissions: 0o644], ofItemAtPath: url.path)
}

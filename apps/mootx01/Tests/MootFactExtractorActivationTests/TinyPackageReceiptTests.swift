#if os(macOS) && canImport(CoreAI)
import FactExtractionKitProviders
import Foundation
import ModelRuntimeKit
import Testing
@testable import MootFactExtractorActivation

struct TinyCase: Sendable {
    let name: String
    let receipt: String?
    let precision: String?
    let charge: Int64?
    let installed: Int64?
    let resolved: String?
    let failure: RuntimeFailure?
    let symlink: Bool
}

@Suite("TinyPackageReceipt")
struct TinyPackageReceiptTests {
@Test("Tiny descriptor charges the receipt or installed bytes and resolves precision", arguments: [
    TinyCase(name: "tiny-q4.aimodel", receipt: nil, precision: nil, charge: 13, installed: 13, resolved: "q4", failure: nil, symlink: false),
    TinyCase(name: "tiny-q4.aimodel", receipt: "not json", precision: nil, charge: 113, installed: 113, resolved: "q4", failure: nil, symlink: false),
    TinyCase(name: "tiny-q4.aimodel", receipt: #"{"schema_version":1}"#, precision: nil, charge: 113, installed: 113, resolved: "q4", failure: nil, symlink: false),
    TinyCase(name: "tiny-q4.aimodel", receipt: #"{"schema_version":1,"measured_peak_bytes":1}"#, precision: nil, charge: 113, installed: 113, resolved: "q4", failure: nil, symlink: false),
    TinyCase(name: "tiny-q4.aimodel", receipt: #"{"schema_version":1,"measured_peak_bytes":2000}"#, precision: nil, charge: 2000, installed: 60, resolved: "q4", failure: nil, symlink: false),
    TinyCase(name: "tiny-q4.aimodel", receipt: #"{"schema_version":1,"measured_peak_bytes":4611686018427387904}"#, precision: nil, charge: nil, installed: nil, resolved: nil, failure: .resourceDenied, symlink: false),
    TinyCase(name: "tiny-q4.aimodel", receipt: nil, precision: nil, charge: nil, installed: nil, resolved: nil, failure: .unsupportedPackage, symlink: true),
    TinyCase(name: "tiny-q4.aimodel", receipt: "oversized", precision: nil, charge: nil, installed: nil, resolved: nil, failure: .unsupportedPackage, symlink: false),
    TinyCase(name: "tiny-q4.aimodel", receipt: nil, precision: "q8", charge: 13, installed: 13, resolved: "q8", failure: nil, symlink: false),
    TinyCase(name: "tiny-q8-q4.aimodel", receipt: nil, precision: nil, charge: 13, installed: 13, resolved: "q4", failure: nil, symlink: false),
    TinyCase(name: "tiny.aimodel", receipt: nil, precision: nil, charge: nil, installed: nil, resolved: nil, failure: .unsupportedPackage, symlink: false),
    TinyCase(name: "tiny-q4.aimodel", receipt: #"{"schema_version":1,"precision":"q8"}"#, precision: nil, charge: 113, installed: 113, resolved: "q4", failure: nil, symlink: false)
])
func tinyDescriptorReceiptAndPrecision(_ row: TinyCase) throws {
    let root = FileManager.default.temporaryDirectory.appendingPathComponent("tiny-receipt-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: root) }
    let asset = root.appendingPathComponent(row.name)
    try FileManager.default.createDirectory(at: asset, withIntermediateDirectories: true)
    try Data("placeholder".utf8).write(to: asset.appendingPathComponent("main.mlirb"))
    let tokenizer = root.appendingPathComponent("tokenizer.json")
    try Data("{}".utf8).write(to: tokenizer)
    let receipt = root.appendingPathComponent(NuExtractExportReceipt.fileName)
    if let text = row.receipt {
        let bytes = row.charge == 2000 ? text : text.padding(toLength: text == "oversized" ? 65_537 : 100, withPad: " ", startingAt: 0)
        try Data(bytes.utf8).write(to: receipt)
    }
    if row.symlink { try FileManager.default.createSymbolicLink(at: receipt, withDestinationURL: tokenizer) }
    if let failure = row.failure {
        #expect(throws: failure) {
            try ProcessModelRuntime.tinyDescriptor(assetURL: asset, tokenizerURL: tokenizer, modelVersion: "fixture", coreAIPrecision: row.precision)
        }
        return
    }
    let descriptor = try ProcessModelRuntime.tinyDescriptor(assetURL: asset, tokenizerURL: tokenizer,
        modelVersion: "fixture", coreAIPrecision: row.precision)
    #expect(descriptor.installedBytes == row.installed)
    #expect(descriptor.estimatedPeakBytes == row.charge)
    #expect(descriptor.precision == row.resolved)
    #expect(descriptor.checkpointRevision == "fixture")
    #expect(descriptor.assets.contains { $0.name == "export-receipt.json" } == (row.receipt != nil))
    if row.charge == 2000 {
        #expect(descriptor.assets.first { $0.name == "export-receipt.json" }?.sha256 == "c8c6e487324cb97b74a074645a70e0989222262dd070d34064b062d37b7ad81b")
    }
}

@Test("Tiny descriptor takes no receipt beside a relative or dotted asset", arguments: ["relative", "dotted"])
func tinyDescriptorTakesNoReceiptBesideARelativeOrDottedAsset(_ pathKind: String) throws {
    let root = FileManager.default.temporaryDirectory.appendingPathComponent("tiny-receipt-path-\(UUID().uuidString)", isDirectory: true)
    defer { try? FileManager.default.removeItem(at: root) }
    let asset = root.appendingPathComponent("tiny-q4.aimodel")
    try FileManager.default.createDirectory(at: asset, withIntermediateDirectories: true)
    try FileManager.default.createDirectory(at: root.appendingPathComponent("sub"), withIntermediateDirectories: true)
    try Data("placeholder".utf8).write(to: asset.appendingPathComponent("main.mlirb"))
    let tokenizer = root.appendingPathComponent("tokenizer.json")
    try Data("{}".utf8).write(to: tokenizer)
    try Data(#"{"schema_version":1,"measured_peak_bytes":2000}"#.utf8)
        .write(to: root.appendingPathComponent(NuExtractExportReceipt.fileName))
    let assetURL = pathKind == "relative"
        ? URL(fileURLWithPath: "tiny-q4.aimodel", isDirectory: true, relativeTo: root)
        : root.appendingPathComponent("sub").appendingPathComponent("..").appendingPathComponent("tiny-q4.aimodel")
    let descriptor = try ProcessModelRuntime.tinyDescriptor(assetURL: assetURL, tokenizerURL: tokenizer, modelVersion: "fixture")
    #expect(!descriptor.assets.contains { $0.name == "export-receipt.json" })
    #expect(descriptor.installedBytes == 13)
    #expect(descriptor.estimatedPeakBytes == 13)
}
}
#endif

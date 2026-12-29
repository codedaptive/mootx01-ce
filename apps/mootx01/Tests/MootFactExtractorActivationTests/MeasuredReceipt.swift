#if os(macOS) && canImport(CoreAI)
import Foundation
import ModelRuntimeKit
import Testing

enum MeasuredReceipt: CaseIterable, Sendable {
    case missing, malformed, wrongSchema, belowInstalled, measuredPeak, symlink, oversized, overBudget

    func check(at url: URL?, bare: Int64, malformed: Int64, wrongSchema: Int64, floored: Int64, measured: Int64,
               _ describe: () throws -> ModelPackageDescriptor) throws {
        let receipt = try #require(url)
        let fm = FileManager.default
        if fm.fileExists(atPath: receipt.path) { try fm.removeItem(at: receipt) }
        let expected: (installed: Int64, peak: Int64, receiptBytes: Int64?)
        switch self {
        case .missing:
            expected = (bare, bare, nil)
        case .malformed:
            try Data("not json".utf8).write(to: receipt)
            expected = (malformed, malformed, 8)
        case .wrongSchema:
            try Data(#"{"schema_version":2,"measured_peak_bytes":300000000}"#.utf8).write(to: receipt)
            expected = (wrongSchema, wrongSchema, 52)
        case .belowInstalled:
            try Data(#"{"schema_version":1,"measured_peak_bytes":1}"#.utf8).write(to: receipt)
            expected = (floored, floored, 44)
        case .measuredPeak:
            try Data(#"{"schema_version":1,"measured_peak_bytes":300000000,"runs":3,"method":"m"}"#.utf8).write(to: receipt)
            expected = (measured, 300_000_000, 74)
        case .symlink, .oversized:
            if self == .symlink { try fm.createSymbolicLink(atPath: receipt.path, withDestinationPath: "missing.json") }
            else { try Data(repeating: 0, count: 65_537).write(to: receipt) }
            #expect(throws: RuntimeFailure.unsupportedPackage) { try describe() }
            return
        case .overBudget:
            try Data(#"{"schema_version":1,"measured_peak_bytes":4611686018427387904}"#.utf8).write(to: receipt)
            #expect(throws: RuntimeFailure.resourceDenied) { try describe() }
            return
        }
        let descriptor = try describe()
        #expect(descriptor.installedBytes == expected.installed)
        #expect(descriptor.estimatedPeakBytes == expected.peak)
        let asset = descriptor.assets.first { $0.name == "export-receipt.json" }
        #expect(asset?.bytes == expected.receiptBytes)
        if let asset { #expect(asset.path == receipt.path) }
        try descriptor.validateAssets()
    }

    static func scratch(_ name: String) throws -> URL {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent("\(name)-receipt-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        return root
    }

    static func placeholderAsset(_ url: URL) throws -> URL {
        try FileManager.default.createDirectory(at: url, withIntermediateDirectories: true)
        try Data("placeholder".utf8).write(to: url.appendingPathComponent("weights.bin"))
        return url
    }
}
#endif

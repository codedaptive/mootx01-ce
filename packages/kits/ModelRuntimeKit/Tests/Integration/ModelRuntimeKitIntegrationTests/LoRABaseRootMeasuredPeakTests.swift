// codechi:test zit
import Foundation
import ModelRuntimeKit
import ModelRuntimeKitTestSupport
import Testing

struct LoRABaseRootMeasuredPeakTests {
    @Test(arguments: [
        "peak above installed", "peak below installed", "missing", "unreadable", "unparsable", "no peak",
        "symlink", "oversized", "directory", "per-asset with root", "per-asset without root",
    ])
    func rootMeasuredPeak(scenario: String) throws {
        let directory = try LoRAFixtureWriter.temporaryDirectory()
        let receipt = ModelPackageReceipt.url(in: directory)
        defer {
            if scenario == "unreadable" {
                try? FileManager.default.setAttributes([.posixPermissions: 0o600], ofItemAtPath: receipt.path)
            }
            try? FileManager.default.removeItem(at: directory)
        }
        let installed = try InstalledModelPackage(
            id: "base", kind: "extractor", runtime: "coreai", archiveSHA256: LoRAFixtureWriter.checkpoint,
            weightsID: "base@\(LoRAFixtureWriter.checkpoint)", files: [
                InstalledModelPackage.File(path: "f0", sha256: LoRAFixtureWriter.checkpoint, bytes: 60),
                InstalledModelPackage.File(path: "f1", sha256: LoRAFixtureWriter.checkpoint, bytes: 40),
            ])
        switch scenario {
        case "peak above installed":
            try Data(#"{"schema_version":1,"measured_peak_bytes":500}"#.utf8).write(to: receipt)
        case "peak below installed":
            try Data(#"{"schema_version":1,"measured_peak_bytes":50}"#.utf8).write(to: receipt)
        case "unreadable":
            try Data(#"{"schema_version":1,"measured_peak_bytes":500}"#.utf8).write(to: receipt)
            try FileManager.default.setAttributes([.posixPermissions: 0o000], ofItemAtPath: receipt.path)
        case "unparsable":
            try Data("not json".utf8).write(to: receipt)
        case "no peak":
            try Data(#"{"schema_version":1}"#.utf8).write(to: receipt)
        case "symlink":
            let target = directory.appendingPathComponent("target.json")
            try Data(#"{"schema_version":1,"measured_peak_bytes":500}"#.utf8).write(to: target)
            try FileManager.default.createSymbolicLink(at: receipt, withDestinationURL: target)
        case "oversized":
            try Data(repeating: 0x20, count: ModelReceiptFile.maximumBytes + 1).write(to: receipt)
        case "directory":
            try FileManager.default.createDirectory(at: receipt, withIntermediateDirectories: false)
        case "per-asset with root", "per-asset without root":
            for (name, peak) in [("prefill.aimodel", 1000), ("decode.onnx", 2000)] {
                try Data().write(to: directory.appendingPathComponent(name))
                try Data("{\"schema_version\":1,\"measured_peak_bytes\":\(peak)}".utf8)
                    .write(to: directory.appendingPathComponent("\(name).export-receipt.json"))
            }
            if scenario == "per-asset with root" {
                try Data(#"{"schema_version":1,"measured_peak_bytes":7}"#.utf8).write(to: receipt)
            }
        default: break
        }
        if ["symlink", "oversized", "directory"].contains(scenario) {
            #expect {
                try LoRABaseCharge.bytes(measuredPeakBytes: LoRABaseCharge.rootMeasuredPeak(in: directory), installed: installed)
            } throws: { error in
                guard case .tampered = error as? ModelPackageReceiptError else { return false }
                return true
            }
            return
        }
        let peak = try LoRABaseCharge.rootMeasuredPeak(in: directory)
        if scenario == "per-asset with root" { #expect(peak == 7) }
        if scenario == "per-asset without root" { #expect(peak == nil) }
        #expect(LoRABaseCharge.bytes(measuredPeakBytes: peak, installed: installed) ==
                (scenario == "peak above installed" ? 500 : 100))
    }
}

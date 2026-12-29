#if os(macOS) && canImport(CoreAI)
@testable import FactExtractionKitProviders
import FactExtractionKit
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import Testing

struct CoreAITinyPackageTests {
    @Test("validate accepts only the Core AI Tiny architecture, ABI and precisions", arguments: [
        ("nuextract-coreai-tiny", "coreai-nuextract-v3", "q8", true),
        ("nuextract-coreai-tiny", "coreai-nuextract-v3", "q4", true),
        ("nuextract-candle-tiny", "coreai-nuextract-v3", "q8", false),
        ("nuextract-coreai-tiny", "nuextract-worker-v3", "q8", false),
        ("nuextract-coreai-tiny", "coreai-nuextract-v3", "gguf-q4_0", false),
        ("nuextract-coreai-tiny", "coreai-nuextract-v3", "q16", false),
    ])
    func validateAcceptsOnlyTheCoreAITiny(architecture: String, backendABI: String, precision: String, accepted: Bool) {
        let descriptor = tinyDescriptor([], architecture: architecture, backendABI: backendABI, precision: precision)
        if accepted {
            #expect(throws: Never.self) { try CoreAITinyPackage.validate(descriptor) }
        } else {
            #expect(throws: RuntimeFailure.unsupportedPackage) { try CoreAITinyPackage.validate(descriptor) }
        }
    }

    @Test("tinyBackend refuses a package it cannot load before any load", arguments: [
        (TinyPackageRefusal.architecture, RuntimeFailure.unsupportedPackage), (.taskKind, .unsupportedPackage),
        (.modelDeleted, .assetMismatch), (.unlistedFile, .assetMismatch), (.receiptTampered, .assetMismatch),
    ])
    func tinyBackendRefuses(_ refusal: TinyPackageRefusal, expected: RuntimeFailure) async throws {
        let root = try tinyRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let assets = try tinyFixture(at: root)
        switch refusal {
        case .modelDeleted: try FileManager.default.removeItem(at: root.appendingPathComponent("tiny.aimodel"))
        case .unlistedFile: try Data("x".utf8).write(to: root.appendingPathComponent("tiny.aimodel/extra.bin"))
        case .receiptTampered: try Data(#"{"schema_version":1,"prefill_tokens":128,"measured_peak_bytes":4096}"#.utf8)
            .write(to: root.appendingPathComponent("export-receipt.json"))
        case .architecture, .taskKind: break
        }
        let descriptor = tinyDescriptor(assets,
            architecture: refusal == .architecture ? "nuextract-candle-tiny" : "nuextract-coreai-tiny",
            taskKinds: refusal == .taskKind ? ["classification"] : ["structured-generation"])
        let recorder = TinyLoadRecorder()
        await #expect(throws: expected) {
            _ = try await CoreAITinyPackage.tinyBackend(descriptor: descriptor, aroundLoad: nil,
                claim: CoreAITinyLoadClaim(), load: tinyStandInLoad(recorder))
        }
        #expect(recorder.snapshot().loads == 0)
    }

    @Test("tinyBackend loads through the load path and runs nothing")
    func tinyBackendLoadsThroughTheLoadPathAndRunsNothing() async throws {
        let root = try tinyRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let descriptor = tinyDescriptor(try tinyFixture(at: root))
        let claim = CoreAITinyLoadClaim()
        let recorder = TinyLoadRecorder()
        let failing = tinyFailingLoad(recorder)
        let standIn = tinyStandInLoad(recorder)
        await #expect(throws: FactExtractionError.unavailable("x")) {
            _ = try await CoreAITinyPackage.tinyBackend(descriptor: descriptor, aroundLoad: nil, claim: claim, load: failing)
        }
        _ = try await CoreAITinyPackage.tinyBackend(descriptor: descriptor, aroundLoad: { {} }, claim: claim, load: standIn)
        let loaded = recorder.snapshot()
        let configuration = try #require(loaded.configuration)
        #expect(loaded.loads == 2 && loaded.aroundLoadGiven && loaded.inferences == 0)
        #expect(configuration.assetURL.path == root.appendingPathComponent("tiny.aimodel").path)
        #expect(configuration.tokenizerURL.path == root.appendingPathComponent("tokenizer.json").path)
        #expect(configuration.modelVersion == "r1" && configuration.prefillTokens == 64)
        #expect(configuration.maximumNewTokens == 1024 && configuration.preferredUnit == .gpu)
        #expect(recorder.snapshot().loads == 2)
    }

    @Test("tinyBackend loads a package with no receipt, leaving the prefill shape to the engine")
    func tinyBackendLoadsAPackageWithoutAReceipt() async throws {
        let root = try tinyRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let assets = try tinyFixture(at: root).filter { $0.name != "export-receipt.json" }
        try FileManager.default.removeItem(at: root.appendingPathComponent("export-receipt.json"))
        let recorder = TinyLoadRecorder()
        _ = try await CoreAITinyPackage.tinyBackend(descriptor: tinyDescriptor(assets), aroundLoad: nil,
            claim: CoreAITinyLoadClaim(), load: tinyStandInLoad(recorder))
        let configuration = try #require(recorder.snapshot().configuration)
        #expect(configuration.prefillTokens == nil)
        let flag = try #require(configuration.workerArguments.firstIndex(of: "--prefill-tokens"))
        #expect(configuration.workerArguments[flag + 1] == "1024")
    }

    @Test("the Tiny is charged the larger of its peak and its installed bytes, its installed bytes without a peak", arguments: [
        (Int64?.some(4096), Int64(94), Int64(4096)), (90, 94, 94), (nil, 94, 94),
        (nil, 10_000_000_000, 10_000_000_000), (10, 10, 10), (11, 10, 11),
    ])
    func chargedPeakBytesIsTheLargerOfThePeakAndInstalled(measured: Int64?, installed: Int64, expected: Int64) {
        #expect(CoreAITinyPackage.chargedPeakBytes(measuredPeakBytes: measured, installed: installed) == expected)
    }

    // Rust twin: onnx_tiny_package::tests::charge_logging_logs_one_line_when_the_peak_is_below_installed.
    @Test(arguments: [
        (Int64?.some(1), Int64(10), ["FactExtractionKit: Tiny export receipt measured_peak_bytes 1 is below installed 10; charging installed"]),
        (10, 10, []), (11, 10, []), (nil, 10, []),
    ])
    func chargeLoggingLogsOneLineWhenThePeakIsBelowInstalled(measured: Int64?, installed: Int64, lines: [String]) {
        var logged: [String] = []
        _ = chargeLogging(measuredPeakBytes: measured, installed: installed, label: CoreAITinyPackage.chargeLabel) { logged.append($0) }
        #expect(logged == lines)
    }

    @Test("the Tiny's precision comes from the setting, then the last q8 or q4 segment of the asset name", arguments: [
        (String?.some("q8"), "x-q4.aimodel", String?.some("q8")), ("q2", "x-q8.aimodel", nil),
        (nil, "x-q8.aimodel", "q8"), (nil, "x-q4.aimodel", "q4"), (nil, "e-v22-q8-m8192.aimodel", "q8"),
        (nil, "x-q4-q8.aimodel", "q8"), (nil, "xq8.aimodel", nil), (nil, "x.aimodel", nil),
    ])
    func precisionComesFromTheSettingThenTheAssetName(setting: String?, asset: String, expected: String?) {
        let assetURL = URL(fileURLWithPath: "/models/" + asset, isDirectory: true)
        #expect(CoreAITinyPackage.precision(setting: setting, assetURL: assetURL) == expected)
    }

    @Test("the missing-precision reason names the setting that supplies it")
    func missingPrecisionReasonNamesTheSetting() {
        #expect(CoreAITinyPackage.missingPrecisionReason.contains("fact_extraction.coreai_precision"))
    }

    @Test("unload releases the claim once, never a claim a later load took")
    func unloadReleasesTheClaimOnce() async throws {
        let root = try tinyRoot()
        defer { try? FileManager.default.removeItem(at: root) }
        let descriptor = tinyDescriptor(try tinyFixture(at: root))
        let claim = CoreAITinyLoadClaim()
        let recorder = TinyLoadRecorder()
        let load = { try await CoreAITinyPackage.tinyBackend(descriptor: descriptor, aroundLoad: nil, claim: claim,
                                                             load: tinyStandInLoad(recorder)) }
        let a = try await load()
        await a.unload()
        await a.unload()
        let b = try await load()
        #expect(recorder.snapshot().loads == 2)
        await a.unload()
        await #expect(throws: RuntimeFailure.resourceDenied) { _ = try await load() }
        await b.unload()
        _ = try await load()
        #expect(recorder.snapshot().loads == 3)
    }

    @Suite(.serialized) struct ProcessClaim {
        @Test("the shipped path takes the process claim")
        func theShippedPathTakesTheProcessClaim() async throws {
            let root = try tinyRoot()
            defer { try? FileManager.default.removeItem(at: root) }
            let descriptor = tinyDescriptor(try tinyFixture(at: root))
            try CoreAITinyLoadClaim.process.claim()
            defer { CoreAITinyLoadClaim.process.release() }
            await #expect(throws: RuntimeFailure.resourceDenied) {
                _ = try await CoreAITinyPackage.tinyBackend(descriptor: descriptor, judgeTemplateSHA256: nil)
            }
        }
    }
}
#endif

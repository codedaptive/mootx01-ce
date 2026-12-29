#if os(macOS) && canImport(CoreAI)
import Foundation
import GeniusLocusKit
import ModelRuntimeKit
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

@Suite struct MeasuredBackendReceiptTests {
    @Test(arguments: [(11, nil), (4_294_967_296, .resourceDenied), (Int64.max, .unsupportedPackage)] as [(Int64, RuntimeFailure?)])
    func chargeWithoutReceiptLocation(modelBytes: Int64, failure: RuntimeFailure?) throws {
        let assets = [ModelAsset(name: "model", path: "/model", sha256: String(repeating: "a", count: 64), bytes: modelBytes),
                      ModelAsset(name: "tokenizer", path: "/tokenizer", sha256: String(repeating: "b", count: 64), bytes: 2)]
        if let failure {
            #expect(throws: failure) { try ProcessModelRuntime.measuredCharge(assets, receiptAt: nil) }
            return
        }
        let charge = try ProcessModelRuntime.measuredCharge(assets, receiptAt: nil)
        #expect(charge.assets == assets)
        #expect(charge.installed == 13)
        #expect(charge.peak == 13)
    }

    @Test("GLiClass charges the larger of installed bytes and a usable peak", arguments: MeasuredReceipt.allCases)
    func classifierChargesItsReceipt(_ row: MeasuredReceipt) throws {
        let root = try MeasuredReceipt.scratch("classifier")
        defer { try? FileManager.default.removeItem(at: root) }
        let model = try MeasuredReceipt.placeholderAsset(root.appendingPathComponent("gliclass-edge-fp32.aimodel"))
        let tokenizer = root.appendingPathComponent("tokenizer.json")
        try Data("{}".utf8).write(to: tokenizer)
        try row.check(at: ModelPackageReceipt.url(beside: model),
                      bare: 13, malformed: 21, wrongSchema: 65, floored: 57, measured: 87) {
            try ProcessModelRuntime.classifierDescriptor(modelURL: model, tokenizerURL: tokenizer, checkpointRevision: "v1")
        }
    }

    @Test("The FDC classifier's descriptor is a classification package of the lattice architecture")
    func classifierDescriptorIsTheLatticePackage() throws {
        let root = try MeasuredReceipt.scratch("fdc-descriptor")
        defer { try? FileManager.default.removeItem(at: root) }
        let descriptor = try otherCoreAIDescriptors(in: root).fdc
        #expect(descriptor.supportedTaskKinds.contains("classification"))
        #expect(descriptor.architecture == "fdc-lattice-gliclass-fgz-coreai")
        #expect(descriptor.precision == "fp16")
    }

    @Test("The lattice builder takes only absolute classifier paths, as the Rust twin does, and scores with the instruct-edge filing recipe")
    func latticeBuilderRefusesRelativePaths() throws {
        let root = try MeasuredReceipt.scratch("lattice-settings")
        defer { try? FileManager.default.removeItem(at: root) }
        let model = try MeasuredReceipt.placeholderAsset(root.appendingPathComponent("gliclass-edge-fp32.aimodel"))
        let tokenizer = root.appendingPathComponent("tokenizer.json")
        try Data("{}".utf8).write(to: tokenizer)
        try Data(#"{"schema_version":1,"measured_peak_bytes":300000000}"#.utf8)
            .write(to: try #require(ModelPackageReceipt.url(beside: model)))
        func settings(_ model: String, _ tokenizer: String) throws {
            let config: [String: Any] = [
                "fact_extraction": ["classifier_coreai_asset": model, "classifier_tokenizer": tokenizer, "classifier_version": "v1"],
                "fdc_scoring": ["enabled": true, "profile_id": "p", "policy_revision": "r", "minimum_score": 0.5, "quality_rank": 1]]
            try JSONSerialization.data(withJSONObject: config).write(to: root.appendingPathComponent("config.json"))
        }
        func build() -> LatticeScorerActivation? {
            LatticeScorerBuilder.build(settingsDirectory: root, executableURL: root.appendingPathComponent("bin/mootx01"),
                                       mootai: ProcessModelRuntime.MootAIChildSlot())
        }
        try settings(model.path, tokenizer.path)
        #expect((build()?.scorer as? RuntimeLatticeScorer)?.providerRecipeID == "gliclass-instruct-edge-fdc-filing-v1")
        try settings("gliclass-edge-fp32.aimodel", tokenizer.path)
        #expect(build() == nil)
        try settings(model.path, "tokenizer.json")
        #expect(build() == nil)
    }

    @Test("LLMLingua-2 charges the larger of installed bytes and a usable peak", arguments: MeasuredReceipt.allCases)
    func llmlinguaChargesItsReceipt(_ row: MeasuredReceipt) throws {
        let root = try MeasuredReceipt.scratch("llmlingua")
        defer { try? FileManager.default.removeItem(at: root) }
        let model = try MeasuredReceipt.placeholderAsset(root.appendingPathComponent("mbert-ne-fp16-v3.aimodel"))
        let tokenizer = root.appendingPathComponent("tokenizer.json")
        let budget = root.appendingPathComponent("cl100k_base.tiktoken")
        try Data("{}".utf8).write(to: tokenizer)
        try Data("a 0\n".utf8).write(to: budget)
        try row.check(at: ModelPackageReceipt.url(beside: model),
                      bare: 17, malformed: 25, wrongSchema: 69, floored: 61, measured: 91) {
            try ProcessModelRuntime.llmlinguaDescriptor(modelURL: model, tokenizerURL: tokenizer,
                budgetTokenizerURL: budget, checkpointRevision: "v1", profile: .mbert, precision: "fp16")
        }
    }

    @Test("The Arctic selector charges the larger of installed bytes and a usable peak", arguments: MeasuredReceipt.allCases)
    func arcticSelectorChargesItsReceipt(_ row: MeasuredReceipt) throws {
        let root = try ArcticPackageFixture.make()
        defer { try? FileManager.default.removeItem(at: root) }
        try row.check(at: ModelPackageReceipt.url(beside: root.appendingPathComponent("selector.aimodel")),
                      bare: 1_268, malformed: 1_276, wrongSchema: 1_320, floored: 1_312, measured: 1_342) {
            try ProcessModelRuntime.arcticSelectorDescriptor(directory: root)
        }
    }
}
#endif

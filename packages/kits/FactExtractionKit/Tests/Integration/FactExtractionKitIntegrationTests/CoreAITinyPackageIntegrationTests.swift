#if os(macOS) && canImport(CoreAI)
@testable import FactExtractionKitProviders
import FactExtractionKit
import FactExtractionKitTestSupport
import Foundation
import ModelRuntimeKit
import Testing

@Suite(.serialized) struct CoreAITinyPackageIntegrationTests {
    @Test("tinyBackend loads the real Core AI Tiny and records its placement",
          .enabled(if: ProcessInfo.processInfo.environment["MOOTX01_TINY_COREAI_ASSET"] != nil
                       && ProcessInfo.processInfo.environment["MOOTX01_TINY_TOKENIZER"] != nil))
    func tinyBackendLoadsTheRealTiny() async throws {
        let environment = ProcessInfo.processInfo.environment
        let model = URL(fileURLWithPath: try #require(environment["MOOTX01_TINY_COREAI_ASSET"]), isDirectory: true)
        let members = try #require(FileManager.default.subpaths(atPath: model.path)).sorted().filter { path in
            (try? model.appendingPathComponent(path).resourceValues(forKeys: [.isRegularFileKey]).isRegularFile) == true
        }
        let assets = try members.map { try tinyAsset("model/\($0)", model.appendingPathComponent($0)) } + [
            try tinyAsset("tokenizer.json", URL(fileURLWithPath: try #require(environment["MOOTX01_TINY_TOKENIZER"]))),
            try tinyAsset("export-receipt.json", NuExtractExportReceipt.url(beside: model))]
        let precision = try #require(try NuExtractExportReceipt(beside: model).precision)
        _ = ModelPlacements.shared.takeUnsent()
        let backend = try await CoreAITinyPackage.tinyBackend(descriptor: tinyDescriptor(assets, precision: precision),
                                                              judgeTemplateSHA256: nil)
        #expect(ModelPlacements.shared.takeUnsent().contains { $0.model == "tiny" })
        await backend.unload()
    }

    @Test("A Core AI Tiny asset requesting the Neural Engine gives the reference asset's output on every prompt",
          .enabled(if: ProcessInfo.processInfo.environment["MOOTX01_TINY_COREAI_ASSET"] != nil
                       && ProcessInfo.processInfo.environment["MOOTX01_TINY_TOKENIZER"] != nil
                       && ProcessInfo.processInfo.environment["MOOTX01_TINY_REFERENCE_ASSET"] != nil))
    func tinyAssetMatchesTheReferenceOnTheEngine() async throws {
        let environment = ProcessInfo.processInfo.environment
        let tokenizer = URL(fileURLWithPath: try #require(environment["MOOTX01_TINY_TOKENIZER"]))
        let templates = TinyLiveFixtures.templates
        let prompts = try TinyLiveFixtures.prompts()
        let new = try await TinyLiveFixtures.liveRun("new", asset: URL(fileURLWithPath: try #require(environment["MOOTX01_TINY_COREAI_ASSET"]),
                                                       isDirectory: true), tokenizer: tokenizer, prompts: prompts)
        let reference = try await TinyLiveFixtures.liveRun(
            "reference", asset: URL(fileURLWithPath: try #require(environment["MOOTX01_TINY_REFERENCE_ASSET"]), isDirectory: true),
            tokenizer: tokenizer, prompts: prompts)
        let placement = try #require(new.placement)
        #expect(placement.requestedUnit == .neuralEngine)
        #expect(placement.unit == .neuralEngine || placement.unit == .gpu)
        if placement.unit != .neuralEngine {
            #expect(placement.fallbackReason != nil)
        }
        for (index, chunks) in new.extendChunks.enumerated() where index % templates.count != 0 {
            #expect(chunks > 0, "prompt \(index) \(templates[index % templates.count]) fed no extend_b chunks")
        }
        for (index, reused) in new.reused.enumerated() where index % templates.count != 0 {
            #expect(reused > 0, "prompt \(index) reused no span prefix")
        }
        #expect(new.errors.isEmpty, "asset under test threw on prompts \(new.errors)")
        #expect(reference.errors.isEmpty, "reference threw on prompts \(reference.errors)")
        for index in prompts.indices where new.errors[index] == nil && reference.errors[index] == nil {
            let matches = new.texts[index] == reference.texts[index]
            print("tiny q8 live compare prompt \(index) \(templates[index % templates.count]): \(matches ? "match" : "DIFFER")")
            #expect(new.texts[index] == reference.texts[index], "prompt \(index)")
        }
    }
}
#endif

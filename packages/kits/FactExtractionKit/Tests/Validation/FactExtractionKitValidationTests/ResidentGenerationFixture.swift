#if os(macOS) && canImport(CoreAI)
import Foundation
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import ModelRuntimeKit
import ModelRuntimeKitProviders
import ModelRuntimeKitTestSupport

struct ResidentGenerationFixture {
    private struct NoBackendFactory: ModelRuntimeBackendFactory {
        func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
            throw RuntimeFailure.unavailableBackend
        }
    }

    private let environment: [String: String]
    private let baseDirectory: URL
    private let base: CoreAIResidentBase
    let engine: ResidentNuExtractEngine<CoreAIResidentBase, LoRATemplateAdapterLoader>
    let prompt: String

    init(environment env: [String: String], table: TemplateAdapterTable,
         locate: @escaping @Sendable (String) -> URL?) async throws {
        environment = env
        prompt = try #require(env["MOOT_LORA_PROMPT"])
        baseDirectory = URL(fileURLWithPath: try #require(env["MOOT_LORA_COREAI_BASE_DIR"]), isDirectory: true)
        let cache = LoRAAdapterCache(base: try LoRABaseManifest.read(directory: baseDirectory),
            manager: ModelRuntimeManager(limitBytes: .max, hostPolicy: .inline, factory: NoBackendFactory()), locate: locate)
        let extend = env["MOOT_LORA_COREAI_EXTEND_FUNCTION"] ?? "extend_b"
        let asset = try #require(env["MOOT_LORA_COREAI_BASE_ASSET"])
        base = try await CoreAIResidentBase.load(directory: baseDirectory, asset: asset,
            prefill: env["MOOT_LORA_COREAI_PREFILL_FUNCTION"] ?? "prefill_b",
            decode: env["MOOT_LORA_COREAI_DECODE_FUNCTION"] ?? "decode_b",
            extend: extend == "none" ? nil : extend,
            tokenInput: env["MOOT_LORA_COREAI_TOKEN_INPUT"] ?? "input_ids", cache: cache, preferring: .neuralEngine)
        let refusals = ResidentPlacementRecordCheck.refusals(environment: env,
            bundleIdentifier: Bundle.main.bundleIdentifier, osBuild: CoreAICompiledCache.currentOSVersion,
            mainHash: try? CoreAICompiledCache.entryName(hashFile: baseDirectory.appendingPathComponent(asset)
                .appendingPathComponent("main.hash")),
            placement: ModelPlacements.shared.all().last { $0.model == asset })
        try #require(refusals.isEmpty, "\(refusals)")
        let tokenizerURL = URL(fileURLWithPath: try #require(env["MOOT_LORA_TOKENIZER"]))
        let tokenizer = try NuExtractQwenTokenizer(tokenizerJSON: tokenizerURL)
        let product = try CoreAINuExtractWorkerConfiguration(assetURL: baseDirectory, tokenizerURL: tokenizerURL,
            modelVersion: "resident", prefillTokens: base.loadRecord.prefillInputLength)
        engine = ResidentNuExtractEngine(base: base, encode: { tokenizer.encode($0) }, decode: { tokenizer.decode($0) },
            stopIDs: tinyStopIDs(tokenizer), maximumNewTokens: product.maximumNewTokens, table: table,
            loader: LoRATemplateAdapterLoader(cache: cache))
    }

    func validate(_ output: String, adapterID: String) throws {
        let refusal = residentOutputObjectRefusal(output)
        try #require(refusal == nil)
        try #require(!base.loadRecord.assets.isEmpty)
        try #require(base.loadRecord.assets.allSatisfy { !$0.files.isEmpty })
        _ = try ResidentRunReceipts.write(record: base.loadRecord, manifest: base.baseManifest, adapterID: adapterID,
            port: "swift", peakBytes: PeakMemory.bytes(.physFootprint), peakMethod: .physFootprint,
            environment: environment, temporaryDirectory: FileManager.default.temporaryDirectory, outside: baseDirectory)
    }
}
#endif

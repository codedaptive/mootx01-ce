#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import Foundation
import ModelRuntimeKit

extension CoreAITinyPackage {
    public static func tinyBackend(descriptor: ModelPackageDescriptor, judgeTemplateSHA256: String?,
                                   aroundLoad: CoreAINuExtractInlineFactExtractor.AroundLoad? = nil)
        async throws -> any ModelRuntimeBackend {
        try await tinyBackend(descriptor: descriptor, aroundLoad: aroundLoad, claim: .process, load: loadInline)
    }

    static func tinyBackend(descriptor: ModelPackageDescriptor,
                            aroundLoad: CoreAINuExtractInlineFactExtractor.AroundLoad?, claim: CoreAITinyLoadClaim,
                            load: @escaping @Sendable (CoreAINuExtractWorkerConfiguration,
                                                       CoreAINuExtractInlineFactExtractor.AroundLoad?,
                                                       CoreAITinyLoadClaim) async throws -> any FactExtractor)
        async throws -> any ModelRuntimeBackend {
        try validate(descriptor)
        let release = CoreAITinyClaimRelease(claim: claim)
        return try await NuExtractRuntimeBackendFactory(
            makeExtractor: { descriptor in
                let (model, tokenizer) = try descriptor.modelLocations()
                let listed = try NuExtractReceiptFields.listed(in: descriptor)
                try descriptor.validateAssetCoverage(roots: [model, tokenizer] + (listed.map { [$0.url] } ?? []))
                let configuration = try CoreAINuExtractWorkerConfiguration(assetURL: model, tokenizerURL: tokenizer,
                    modelVersion: descriptor.checkpointRevision, prefillTokens: listed?.fields.prefillTokens)
                return try await load(configuration, aroundLoad, claim)
            },
            unload: { _ in release() },
            observedMemory: { _, now in RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now) }
        ).load(descriptor: descriptor)
    }

    private static func loadInline(_ configuration: CoreAINuExtractWorkerConfiguration,
                                   _ aroundLoad: CoreAINuExtractInlineFactExtractor.AroundLoad?,
                                   _ claim: CoreAITinyLoadClaim) async throws -> any FactExtractor {
        let extractor = CoreAINuExtractInlineFactExtractor(configuration: configuration, aroundLoad: aroundLoad,
                                                           placements: .shared, claim: claim)
        _ = try await extractor.runtime()
        return extractor
    }
}
#endif

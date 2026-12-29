#if os(macOS) && canImport(CoreAI)
import CorpusKitProviders
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import MootProductIdentity

extension ProcessModelRuntime {
    /// The LLMLingua-2 token scorer's descriptor over the configured Core AI
    /// asset and its two tokenizers, charged the measured peak of the receipt
    /// beside `modelURL` (`measuredCharge`).
    public static func llmlinguaDescriptor(modelURL: URL, tokenizerURL: URL,
                                           budgetTokenizerURL: URL, checkpointRevision: String,
                                           profile: LLMLinguaProfile = .mbert,
                                           precision: String) throws -> ModelPackageDescriptor {
        // "w8a16" is the single-graph GPU export; "fp16" is the split Neural
        // Engine export. LLMLinguaCoreAIBackendFactory picks the load path from it.
        guard ["w8a16", "fp16"].contains(precision) else { throw RuntimeFailure.unsupportedPackage }
        var assets = try files(in: modelURL, namePrefix: "model/")
        assets.append(try file(tokenizerURL, name: "tokenizer.json"))
        assets.append(try file(budgetTokenizerURL, name: "cl100k_base.tiktoken"))
        // Charged the measured peak of the receipt beside the asset; each
        // precision's asset is measured into its own receipt. The receipt
        // names no asset, so it is bound to this one by its location only.
        let (charged, installed, peak) = try measuredCharge(
            assets, receiptAt: ModelPackageReceipt.url(beside: modelURL))
        assets = charged
        let draft = ModelPackageDescriptor(packageID: "", checkpointRevision: checkpointRevision,
            assets: assets, tokenizerHash: assets.first(where: { $0.name == "tokenizer.json" })!.sha256,
            architecture: profile.coreAIArchitecture, precision: precision,
            backendABI: "coreai-llmlingua2-token-scores-v2", adapterVersion: "microsoft-protected-v2",
            supportedTaskKinds: ["token-scoring", "structured-generation"],
            languages: ["multilingual"], inputLimit: 16_384, outputLimit: 512,
            installedBytes: installed, estimatedPeakBytes: peak)
        let descriptor = ModelPackageDescriptor(packageID: try draft.derivedPackageID(),
            checkpointRevision: draft.checkpointRevision, assets: draft.assets,
            tokenizerHash: draft.tokenizerHash, architecture: draft.architecture,
            precision: draft.precision, backendABI: draft.backendABI,
            adapterVersion: draft.adapterVersion, supportedTaskKinds: draft.supportedTaskKinds,
            languages: draft.languages, inputLimit: draft.inputLimit, outputLimit: draft.outputLimit,
            installedBytes: draft.installedBytes, estimatedPeakBytes: draft.estimatedPeakBytes)
        try descriptor.validateIdentity()
        return descriptor
    }
}
#endif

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
    static func extractor(assetURL: URL, tokenizerURL: URL,
                          modelVersion: String, engine: CoreAINuExtractEngineKind = .tiny,
                          selectorDirectory: URL? = nil, thresholdMode: FactRouterThresholdMode? = nil,
                          qualityLevels: [String: Int] = [:], judgeDirectory: URL? = nil,
                          extractorUnit: FactComputeUnit = .gpu,
                          coreAIPrecision: String? = nil,
                          manager: ModelRuntimeManager = ProcessModelRuntime.manager,
                          observer: (any FactExtractionObserver)? = nil,
                          log: (@Sendable (String) -> Void)? = nil) throws -> any FactExtractor {
        for directory in [installedPackageRoot(assetURL: assetURL), selectorDirectory, judgeDirectory].compactMap({ $0 }) {
            try verifyInstalledRecord(in: directory)
        }
        tinyUnit.set(extractorUnit)
        if extractorUnit != .gpu {
            log?("mootx01: fact_extraction.extractor_unit: the Tiny extractor prefers the \(extractorUnit.rawValue); the compute ladder falls to the gpu, then the cpu")
        }
        let descriptor = try tinyDescriptor(assetURL: assetURL, tokenizerURL: tokenizerURL,
                                            modelVersion: modelVersion, coreAIPrecision: coreAIPrecision)
        let spec = FactExtractorModelSpec(
            providerID: "apple-coreai-nuextract-worker",
            modelID: "numind/NuExtract-1.5-tiny",
            modelVersion: modelVersion,
            schemaVersion: "kgfact-extraction-v1",
            extractorKind: .specializedModel,
            maximumInputCharacters: 12_000, maximumFactsPerSource: 16)
        let runtime = RuntimeFactExtractor(spec: spec, manager: manager,
            descriptor: descriptor, ownerID: UUID().uuidString)
        if judgeDirectory != nil, selectorDirectory == nil {
            throw FactExtractionError.invalidRequest("a judge package needs a selector package")
        }
        if let selectorDirectory {
            switch try SelectorTemplatePackage.architecture(directory: selectorDirectory) {
            case "arctic-cls-multihead-v1": break
            case FactFinderPackage.architectureName:
                return try findersSelectedExtractor(selectorDirectory: selectorDirectory, spec: spec,
                    descriptor: descriptor, runtime: runtime, thresholdMode: thresholdMode,
                    qualityLevels: qualityLevels, judgeDirectory: judgeDirectory,
                    manager: manager, observer: observer, log: log)
            case SelectorTemplatePackage.gliclassV1Architecture:
                throw FactExtractionError.invalidRequest(SelectorTemplatePackage.gliclassV1Refusal)
            case SelectorTemplatePackage.findersV1Architecture:
                throw FactExtractionError.invalidRequest(SelectorTemplatePackage.findersV1Refusal)
            default: throw FactExtractionError.invalidRequest("unsupported selector architecture")
            }
            let judge = try judgePackage(judgeDirectory, selectorDirectory: selectorDirectory)
            let manifest = try ArcticSelectorManifest(directory: selectorDirectory)
            let selectorDescriptor = try arcticSelectorDescriptor(directory: selectorDirectory)
            let selector = try RuntimeArcticFactSelector(directory: selectorDirectory,
                descriptor: selectorDescriptor, manager: manager)
            let library = try FactTemplateLibrary(directory: selectorDirectory.appendingPathComponent("templates"),
                digest: manifest.templateSHA256)
            let selectedSpec = FactExtractorModelSpec(providerID: spec.providerID,
                modelID: spec.modelID, modelVersion: spec.modelVersion,
                schemaVersion: "arctic-selected-tiny-v2/" + RuntimeArcticFactSelector.spanRuleVersion + "/"
                    + manifest.templateSHA256,
                extractorKind: .specializedModel, maximumInputCharacters: 1_000_000,
                maximumFactsPerSource: 64)
            return SelectedTinyFactExtractor(spec: selectedSpec,
                executionIdentity: judgedIdentity(descriptor.packageID + ":" + selectorDescriptor.packageID, judge),
                library: library, selector: selector, judge: try runtimeJudge(judge, manager: manager),
                defaultConfidenceFloor: judge?.defaults.cut, observer: observer) { prompt, budget in
                    try await runtime.generatePrompt(prompt, budget: budget)
                }
        }
        let shaped = TinyFactTemplateAdapter(spec: spec) { prompt, budget in
            try await runtime.generatePrompt(prompt, budget: budget)
        }
        return TinyFactExtractorWrapper(legacy: runtime, shaped: shaped)
    }
}
#endif

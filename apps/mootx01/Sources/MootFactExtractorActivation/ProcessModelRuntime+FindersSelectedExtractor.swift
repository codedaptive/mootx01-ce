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
    static func findersSelectedExtractor(selectorDirectory: URL, spec: FactExtractorModelSpec,
                                         descriptor: ModelPackageDescriptor,
                                         runtime: RuntimeFactExtractor, thresholdMode: FactRouterThresholdMode?,
                                         qualityLevels: [String: Int], judgeDirectory: URL?,
                                         manager: ModelRuntimeManager,
                                         observer: (any FactExtractionObserver)?,
                                         log: (@Sendable (String) -> Void)?) throws -> any FactExtractor {
        let package = try FactFinderPackage(directory: selectorDirectory, runtime: "gliclass-coreai",
                                            thresholdMode: thresholdMode).applyingQualityLevels(qualityLevels)
        log?("mootx01: fact quality levels: " + package.qualityLevelReport)
        let judge = try judgePackage(judgeDirectory, selectorDirectory: selectorDirectory)
        var descriptors: [String: ModelPackageDescriptor] = [:], memberIDs: [String] = []
        for member in package.members {
            let memberDescriptor = member.variant.kind == .gliclass
                ? try gliclassMemberDescriptor(directory: member.seed.directory)
                : try arcticMemberDescriptor(directory: member.seed.directory)
            descriptors[member.seed.name] = memberDescriptor
            memberIDs.append(memberDescriptor.packageID)
        }
        let selector = try RuntimeFactFinders(package: package, descriptors: descriptors, manager: manager)
        // The recipe names the selector kind and the span rule the finders split with,
        // so switching either re-extracts.
        let selectedSpec = FactExtractorModelSpec(providerID: spec.providerID,
            modelID: spec.modelID, modelVersion: spec.modelVersion,
            schemaVersion: "kgf-finders-selected-tiny-v2/" + RuntimeArcticFactSelector.spanRuleVersion + "/"
                + package.templateSHA256,
            extractorKind: .specializedModel, maximumInputCharacters: 1_000_000,
            maximumFactsPerSource: 64)
        // The identity covers the Tiny package, the manifest (which pins the router config), the split
        // vocabulary and every member, so a change to any of them re-extracts. A threshold mode the
        // setting makes differ from the package's own is appended, so switching it re-extracts; a
        // setting that changes nothing leaves the identity unchanged. Likewise the quality levels: the
        // kinds whose applied rule differs from the rule the default level applies are appended, so an
        // estate at the default levels (or at levels whose rules equal the default's) never re-extracts.
        var identity = ([descriptor.packageID, package.manifestSHA256, package.vocabSHA256] + memberIDs).joined(separator: ":")
        if package.router.mode != package.router.packageMode { identity += ":threshold_mode:" + package.router.mode.rawValue }
        if !package.qualityLevelIdentity.isEmpty { identity += ":quality_levels:" + package.qualityLevelIdentity }
        return SelectedTinyFactExtractor(spec: selectedSpec, executionIdentity: judgedIdentity(identity, judge),
            library: package.library, selector: selector, judge: try runtimeJudge(judge, manager: manager),
            defaultConfidenceFloor: judge?.defaults.cut, observer: observer) { prompt, budget in
                try await runtime.generatePrompt(prompt, budget: budget)
            }
    }
}
#endif

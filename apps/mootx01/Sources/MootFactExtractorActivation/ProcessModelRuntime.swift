#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import MootProductIdentity

/// The native Tiny package is installed once per process and leased by every
/// estate's extractor. Registration reads metadata; weights load on first duty.
public enum ProcessModelRuntime {
    /// Every hosted model runs in a child process (the `mootai` child, the
    /// Tiny's own), so the manager charges and releases them as worker loads.
    static let hostPolicy: RuntimeHostPolicy = .worker

    /// The process's model budget: a quarter of physical memory, at most
    /// 4 GiB (a conservative ceiling; no user preference sets it yet).
    static let processBudgetBytes = Int64(min(ProcessInfo.processInfo.physicalMemory / 4, 4 * 1_024 * 1_024 * 1_024))

    /// Refuses a package whose measured peak alone exceeds the process
    /// budget (`resourceDenied`): no admission could ever load it, so a source
    /// would wait for it for ever; refused here, fact extraction stays off with
    /// the reason.
    static func requireFitsBudget(_ descriptor: ModelPackageDescriptor) throws {
        guard descriptor.estimatedPeakBytes <= processBudgetBytes else { throw RuntimeFailure.resourceDenied }
    }

    public static let manager: ModelRuntimeManager = {
        ModelRuntimeManager(limitBytes: processBudgetBytes, hostPolicy: ProcessModelRuntime.hostPolicy,
            factory: ProductNativeFactory(tiny: tinyFactory()))
    }()

    struct ProductNativeFactory: ModelRuntimeBackendFactory {
        let tiny: NuExtractRuntimeBackendFactory
        var mootai: MootAIChildSlot = ProcessModelRuntime.mootaiChild

        func load(descriptor: ModelPackageDescriptor) async throws -> any ModelRuntimeBackend {
            if CoreAIHostedClassifier.hosts(descriptor)
                || descriptor.architecture == LatticeClassifierGraph.fgzArchitecture
                || LLMLinguaHostRegistration.registration.matches(descriptor) {
                if descriptor.backendABI == FactJudgeRuntime.backendABI,
                   ProcessModelRuntime.judgeBackends.package(for: descriptor.packageID) == nil {
                    throw RuntimeFailure.unsupportedPackage
                }
                guard let child = mootai.child else { throw RuntimeFailure.unavailableBackend }
                return try await child.backend(descriptor: descriptor,
                    judgeTemplateSHA256: ProcessModelRuntime.judgeBackends.judgeTemplateSHA256(for: descriptor))
            }
            return try await tiny.load(descriptor: descriptor)
        }
    }
}
#endif

#if os(macOS) && canImport(CoreAI)
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import LatticeLibProviders
import ModelRuntimeKit
import ModelRuntimeKitProviders
import MootProductIdentity
import os

extension ProcessModelRuntime {
    /// The process-wide `mootai` child (`ProductNativeFactory`), empty until
    /// an activation installs it (`installMootAIChild`).
    package static let mootaiChild = MootAIChildSlot()

    static func mootAIChildConfiguration(settings: MootProductIdentity.Settings, executableURL: URL)
        -> (executableURL: URL, limits: MootAIChildLimits) {
        (MootProductIdentity.InstalledShare.mootaiExecutable(executableURL: executableURL),
         MootAIChildLimits(
             idleSeconds: TimeInterval(settings.mootaiIdleSeconds),
             maximumRequests: settings.mootaiMaximumRequests))
    }

    /// Install the process's `mootai` child into `slot` from the settings in
    /// `settingsDirectory` (`mootAIChildConfiguration`), running the `mootai`
    /// beside `executableURL`, the product executable the activating caller
    /// names, and return the installed child. A child already installed is
    /// kept and returned; every activation in one process names the same
    /// executable, so the first install answers for all of them, whatever
    /// their order. When `mootai` is not an executable file there, nothing is
    /// installed, the reason is logged once per slot, and the hosted models
    /// and the Tiny are unavailable (`RuntimeFailure.unavailableBackend`). A
    /// child that dies on a package clears that package's compiled cache
    /// entries (`clearCompiledCache(after:)`).
    @discardableResult
    static func installMootAIChild(settingsDirectory: URL, executableURL: URL,
                                   into slot: MootAIChildSlot = ProcessModelRuntime.mootaiChild)
        -> MootAIChild? {
        slot.install({
            let configuration = mootAIChildConfiguration(
                settings: MootProductIdentity.Settings.load(configurationDirectory: settingsDirectory),
                executableURL: executableURL)
            return try MootAIChild(
                executableURL: configuration.executableURL, limits: configuration.limits,
                onChildDeath: { ProcessModelRuntime.clearCompiledCache(after: $0) })
        }, unavailable: { error in
            Logger(subsystem: "com.mootx01.kit", category: "MootFactExtractorActivation")
                .error("mootai is unavailable, so the hosted models and the Tiny extractor are off: \(ProcessModelRuntime.refusalReason(error), privacy: .public)")
        })
    }

    /// Remove the compiled Core AI cache entries of `descriptor`'s assets,
    /// for a `mootai` child that died on it (`onChildDeath`), with
    /// install's exact-path rule under the product's process names; logged
    /// either way, since there is no caller to refuse to.
    static func clearCompiledCache(after descriptor: ModelPackageDescriptor) {
        let log = Logger(subsystem: "com.mootx01.kit", category: "MootFactExtractorActivation")
        do {
            let removed = try CoreAICompiledCache.clear(entryNames: CoreAICompiledCache.entryNames(descriptor: descriptor),
                                                        root: CoreAICompiledCache.defaultRoot)
            log.error("mootai child died on package \(descriptor.packageID, privacy: .public); removed \(removed.count, privacy: .public) compiled cache entries so the next load compiles afresh")
        } catch {
            log.error("mootai child died on package \(descriptor.packageID, privacy: .public); its compiled cache entries could not be cleared: \(String(describing: error), privacy: .public)")
        }
    }
}
#endif

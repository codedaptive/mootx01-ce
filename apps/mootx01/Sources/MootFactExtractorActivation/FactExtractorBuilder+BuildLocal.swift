import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKit
import MootProductIdentity

extension FactExtractorBuilder {
    /// Whether a NuExtract selection under the master gate names a provider
    /// in `settingsDirectory`'s `config.json` other than NuExtract, or the
    /// file is refused; either is logged and turns extraction off.
    private static func refusesProvider(
        masterSetting: EstatePreferenceValue,
        extractorSetting: EstatePreferenceValue,
        settingsDirectory: URL,
        log: @escaping @Sendable (String) -> Void
    ) -> Bool {
        guard masterSetting == .on, extractorSetting == .nuextract else { return false }
        // Through the one config reader, so a file it refuses is refused before the provider is
        // looked at.
        do {
            if let provider = try ArcticSelectorConfiguration.provider(settingsDirectory: settingsDirectory),
               (provider as? String).map({ ["nuextract", "tiny"].contains($0) }) != true {
                log("mootx01: unsupported fact extraction provider")
                return true
            }
        } catch {
            log("mootx01: fact extraction configuration is invalid: \(FactChainSwitches.reason(error))")
            return true
        }
        return false
    }

#if os(macOS)
    static func buildLocal(
        masterSetting: EstatePreferenceValue,
        extractorSetting: EstatePreferenceValue,
        settingsDirectory: URL,
        preferences: FactChainPreferences,
        executableURL: URL,
        mootai: ProcessModelRuntime.MootAIChildSlot,
        observer: (any FactExtractionObserver)?,
        log: @escaping @Sendable (String) -> Void
    ) -> (any FactExtractor)? {
        if refusesProvider(masterSetting: masterSetting, extractorSetting: extractorSetting,
                           settingsDirectory: settingsDirectory, log: log) { return nil }
        let selectorDirectory: URL?, judgeDirectory: URL?, thresholdMode: FactRouterThresholdMode?
        let extractorUnit: FactComputeUnit, qualityLevels: [String: Int]
        do {
            let configured = masterSetting == .on && extractorSetting == .nuextract
            selectorDirectory = configured ? try ArcticSelectorConfiguration.directory(settingsDirectory: settingsDirectory) : nil
            judgeDirectory = configured ? try ArcticSelectorConfiguration.judgeDirectory(settingsDirectory: settingsDirectory,
                                                                                          preferences: preferences) : nil
            thresholdMode = configured ? try ArcticSelectorConfiguration.thresholdMode(preferences) : nil
            extractorUnit = configured ? try preferences.extractorUnit() : .gpu
            qualityLevels = configured ? try ArcticSelectorConfiguration.qualityLevels(preferences) : [:]
        }
        catch { log("mootx01: fact extraction selector, judge, threshold, extractor unit or quality level configuration is invalid: \(FactChainSwitches.reason(error))"); return nil }
        let settings = MootProductIdentity.Settings.load(configurationDirectory: settingsDirectory)
        if masterSetting == .on, extractorSetting == .nuextract {
            ProcessModelRuntime.installMootAIChild(settingsDirectory: settingsDirectory, executableURL: executableURL,
                                                   into: mootai)
        }
        if masterSetting == .on, extractorSetting == .nuextract,
           let packagePath = settings.factExtractionNativePackage {
            do {
                let packageURL = URL(fileURLWithPath: packagePath)
                let locations = try CoreAITinyFactExtractorFactory.packageLocations(packageURL)
                return try ProcessModelRuntime.extractor(assetURL: locations.asset,
                    tokenizerURL: locations.tokenizer,
                    modelVersion: locations.revision, selectorDirectory: selectorDirectory,
                    thresholdMode: thresholdMode, qualityLevels: qualityLevels, judgeDirectory: judgeDirectory,
                    extractorUnit: extractorUnit, coreAIPrecision: settings.factExtractionCoreAIPrecision,
                    manager: ProcessModelRuntime.manager(over: mootai), observer: observer, log: log)
            } catch {
                log("mootx01: native fact package is unavailable: \(error)")
                return nil
            }
        }
        return build(
            masterSetting: masterSetting,
            extractorSetting: extractorSetting,
            settings: settings,
            settingsDirectory: settingsDirectory,
            executableURL: executableURL,
            appleAvailable: { appleExtractorAvailable() },
            makeApple: { makeAppleExtractor() },
            makeNuExtract: { asset, tokenizer, version in
                try ProcessModelRuntime.extractor(assetURL: asset, tokenizerURL: tokenizer,
                    modelVersion: version, selectorDirectory: selectorDirectory,
                    thresholdMode: thresholdMode, qualityLevels: qualityLevels, judgeDirectory: judgeDirectory,
                    extractorUnit: extractorUnit, coreAIPrecision: settings.factExtractionCoreAIPrecision,
                    manager: ProcessModelRuntime.manager(over: mootai), observer: observer, log: log)
            },
            log: log)
    }
#else
    /// The estate's selected extractor before the Jev judge stage (`build`);
    /// NuExtract does not run on iOS.
    static func buildLocal(
        masterSetting: EstatePreferenceValue,
        extractorSetting: EstatePreferenceValue,
        settingsDirectory: URL,
        preferences: FactChainPreferences,
        executableURL: URL,
        observer: (any FactExtractionObserver)?,
        log: @escaping @Sendable (String) -> Void
    ) -> (any FactExtractor)? {
        if refusesProvider(masterSetting: masterSetting, extractorSetting: extractorSetting,
                           settingsDirectory: settingsDirectory, log: log) { return nil }
        if masterSetting == .on, extractorSetting == .nuextract {
            log("mootx01: NuExtract fact extractor is selected but unavailable on iOS")
            return nil
        }
        return build(
            masterSetting: masterSetting,
            extractorSetting: extractorSetting,
            settings: MootProductIdentity.Settings.load(
                configurationDirectory: settingsDirectory),
            settingsDirectory: settingsDirectory,
            executableURL: executableURL,
            appleAvailable: { appleExtractorAvailable() },
            makeApple: { makeAppleExtractor() },
            makeNuExtract: { _, _, _ in
                throw FactExtractionError.unavailable(
                    "CoreAI NuExtract is unavailable on iOS")
            },
            log: log)
    }
#endif
}

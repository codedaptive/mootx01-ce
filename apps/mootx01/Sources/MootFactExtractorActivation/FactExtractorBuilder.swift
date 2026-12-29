import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKit
import MootProductIdentity

/// Product composition for the Swift fact-extraction providers. The estate
/// preference decides the provider; the on/off preference remains the master
/// gate. Model paths are loaded through MootProductIdentity.Settings, with the
/// staged product model directory as the no-config fallback.
public enum FactExtractorBuilder {
    public static let bundledModelID = "nuextract-tiny-v1.5"
    public static let bundledModelVersion = "63e2e80c804d9c97f3f19a4aa25613e7beca83c9"
    public static let bundledCoreAIAssetName = "nuextract-tiny-v1.5-v11s-8k-b1-q8.aimodel"
    public static let bundledTokenizerName = "tokenizer.json"

    /// The estate's selected extractor, or nil when the master gate is off or
    /// the selected provider cannot be activated (the reason is logged). When
    /// the estate's preferences turn the Jev judge on and hold a key, the
    /// selected-Tiny extractor's judge stage is the Jev judge over its local
    /// judge (`JevFactJudge`); otherwise nothing leaves the device.
    /// `observer` receives a selected-Tiny extractor's observations
    /// (`FactExtractionObserver`); the products pass none, the acceptance
    /// harness passes its recorder. It changes nothing the extractor does.
    /// `preferences` is the served estate's preferences snapshot: the judge
    /// and threshold-mode rows and the per-kind quality levels (the package
    /// paths stay in `settingsDirectory`'s `config.json`). `jevKeySource` reads the estate's Jev key in force
    /// (`FactChainPreferences.liveJevKey(_:)`), so turning the Jev switch off
    /// or clearing the key stops requests at once in a running server. Without
    /// it there is no Jev judge at all: a key that could not be revoked is
    /// never handed out. `executableURL` is the product executable the caller
    /// resolved: when `config.json` names no NuExtract files, NuExtract is
    /// looked for (`resolveNuExtractAssets`) first in the configured models
    /// directory, then in the share beside its install directory, and a
    /// NuExtract selection installs the
    /// process's `mootai` child from the `mootai` beside it
    /// (`ProcessModelRuntime.installMootAIChild`), which runs the Tiny and the
    /// selector's models.
    public static func build(
        masterSetting: EstatePreferenceValue,
        extractorSetting: EstatePreferenceValue,
        settingsDirectory: URL,
        preferences: FactChainPreferences,
        executableURL: URL,
        observer: (any FactExtractionObserver)? = nil,
        log: @escaping @Sendable (String) -> Void = { line in
            guard let data = "\(line)\n".data(using: .utf8) else { return }
            try? FileHandle.standardError.write(contentsOf: data)
        },
        jevTransport: any JevTransport = URLSessionJevTransport(),
        jevKeySource: (@Sendable () async -> JevKey?)? = nil
    ) -> (any FactExtractor)? {
#if os(macOS)
        build(masterSetting: masterSetting, extractorSetting: extractorSetting,
              settingsDirectory: settingsDirectory, preferences: preferences, executableURL: executableURL,
              mootai: ProcessModelRuntime.mootaiChild, observer: observer, log: log,
              jevTransport: jevTransport, jevKeySource: jevKeySource)
#else
        let local = buildLocal(masterSetting: masterSetting, extractorSetting: extractorSetting,
                               settingsDirectory: settingsDirectory, preferences: preferences,
                               executableURL: executableURL, observer: observer, log: log)
        return withJevJudge(local, preferences: preferences, transport: jevTransport, keySource: jevKeySource, log: log)
#endif
    }
}

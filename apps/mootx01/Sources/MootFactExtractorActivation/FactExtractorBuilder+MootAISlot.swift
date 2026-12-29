#if os(macOS)
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKit
import MootProductIdentity

extension FactExtractorBuilder {
    /// `build(masterSetting:extractorSetting:settingsDirectory:preferences:executableURL:observer:log:jevTransport:jevKeySource:)`
    /// installing a NuExtract selection's `mootai` child into `mootai`. The
    /// extractor's hosted models and the Tiny load through
    /// `ProcessModelRuntime.manager(over:)` for `mootai`, so the process slot
    /// keeps the process manager and a test's slot gets its own.
    package static func build(
        masterSetting: EstatePreferenceValue,
        extractorSetting: EstatePreferenceValue,
        settingsDirectory: URL,
        preferences: FactChainPreferences,
        executableURL: URL,
        mootai: ProcessModelRuntime.MootAIChildSlot,
        observer: (any FactExtractionObserver)? = nil,
        log: @escaping @Sendable (String) -> Void = { line in
            guard let data = "\(line)\n".data(using: .utf8) else { return }
            try? FileHandle.standardError.write(contentsOf: data)
        },
        jevTransport: any JevTransport = URLSessionJevTransport(),
        jevKeySource: (@Sendable () async -> JevKey?)? = nil
    ) -> (any FactExtractor)? {
        let local = buildLocal(masterSetting: masterSetting, extractorSetting: extractorSetting,
                               settingsDirectory: settingsDirectory, preferences: preferences,
                               executableURL: executableURL, mootai: mootai, observer: observer, log: log)
        return withJevJudge(local, preferences: preferences, transport: jevTransport, keySource: jevKeySource, log: log)
    }
}
#endif

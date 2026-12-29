import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import GeniusLocusKit
import MootProductIdentity

extension FactExtractorBuilder {
    static func build(
        masterSetting: EstatePreferenceValue,
        extractorSetting: EstatePreferenceValue,
        settings: MootProductIdentity.Settings,
        settingsDirectory: URL,
        executableURL: URL,
        appleAvailable: () -> Bool,
        makeApple: () -> (any FactExtractor)?,
        makeNuExtract: (URL, URL, String) throws -> any FactExtractor,
        log: (String) -> Void
    ) -> (any FactExtractor)? {
        guard masterSetting == .on else { return nil }

        switch extractorSetting {
        case .apple:
            return apple(masterSetting: masterSetting, available: appleAvailable, make: makeApple, log: log)

        case .nuextract:
            guard let assets = resolveNuExtractAssets(
                settings: settings,
                settingsDirectory: settingsDirectory,
                executableURL: executableURL)
            else {
                log("mootx01: NuExtract fact extractor is selected but no configured or bundled model is available")
                return nil
            }
            do {
                return try makeNuExtract(
                    assets.assetURL, assets.tokenizerURL, assets.modelVersion)
            } catch {
                log("mootx01: NuExtract fact extractor is unavailable: \(error)")
                return nil
            }

        case .on, .off:
            log("mootx01: unsupported fact_extractor preference \(extractorSetting.rawValue.debugDescription)")
            return nil
        }
    }
}

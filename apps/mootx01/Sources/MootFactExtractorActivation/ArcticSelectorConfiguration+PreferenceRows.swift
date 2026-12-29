import Foundation
import FactExtractionKit
import FactExtractionKitProviders
import GeniusLocusKit

extension ArcticSelectorConfiguration {
    /// The `fact_extraction.judge` row as set, or nil when absent (which is off).
    ///
    /// - Throws: when the row is neither `on` nor `off`.
    static func judgeSwitch(_ preferences: FactChainPreferences) throws -> FactJudgeSwitch? {
        guard let name = preferences.rows[.factJudge] else { return nil }
        guard let judge = FactJudgeSwitch(rawValue: name) else {
            throw FactExtractionError.invalidRequest("fact_extraction.judge must be on or off")
        }
        return judge
    }

    /// The `fact_extraction.threshold_mode` row as set, or nil when absent,
    /// which leaves the finder package's own mode (`bins` when it states
    /// none). The setting overrides the package
    /// (`FactFinderPackage.init(directory:runtime:thresholdMode:)`).
    ///
    /// - Throws: when the row is neither `bins` nor `curves`.
    static func thresholdMode(_ preferences: FactChainPreferences) throws -> FactRouterThresholdMode? {
        guard let name = preferences.rows[.factThresholdMode] else { return nil }
        guard let mode = FactRouterThresholdMode(rawValue: name) else {
            throw FactExtractionError.invalidRequest("fact_extraction.threshold_mode must be bins or curves")
        }
        return mode
    }

    /// The quality level rows as levels, kind → level; a kind with no row is
    /// at the default, applied by the finder package.
    ///
    /// - Throws: when a row names no level
    ///   (`fact_extraction.level.<kind> must be 95, 90, 85, 80 or 75`, the
    ///   first such kind in name order).
    static func qualityLevels(_ preferences: FactChainPreferences) throws -> [String: Int] {
        var levels: [String: Int] = [:]
        for (kind, text) in preferences.levels.sorted(by: { $0.key < $1.key }) {
            guard let level = FactQualityLevelSetting.level(named: text) else {
                throw FactExtractionError.invalidRequest(FactQualityLevelSetting.key(kind) + " must be 95, 90, 85, 80 or 75")
            }
            levels[kind] = level
        }
        return levels
    }
}

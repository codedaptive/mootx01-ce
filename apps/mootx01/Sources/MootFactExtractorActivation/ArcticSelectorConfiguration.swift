import Foundation
import FactExtractionKit
import FactExtractionKitProviders
import GeniusLocusKit

enum ArcticSelectorConfiguration {
    /// `fact_extraction.selector_package`, or nil when it is not configured.
    ///
    /// - Throws: every refusal of reading `config.json` (`value(key:settingsDirectory:)`:
    ///   unreadable, not well formed, repeating a key, or it or
    ///   `fact_extraction` not an object), and when the value is not an
    ///   absolute path to an existing directory.
    static func directory(settingsDirectory: URL) throws -> URL? {
        try packageDirectory(key: "selector_package", settingsDirectory: settingsDirectory)
    }

    /// `fact_extraction.provider` as written, or nil when absent. Read
    /// through the same reader as every other key, so a refused file is
    /// refused here first.
    ///
    /// - Throws: every refusal of reading `config.json`.
    static func provider(settingsDirectory: URL) throws -> Any? {
        try value(key: "provider", settingsDirectory: settingsDirectory)
    }

    /// The judge stage as the settings and the installed judge package give
    /// it: the effective switch, where it came from, the package the
    /// extractor runs (nil while the stage is off) and its declared default
    /// cut (nil while off or undeclared).
    struct JudgeState: Equatable {
        let judgeSwitch: FactJudgeSwitch
        let source: FactSettingSource
        let package: URL?
        let defaultCut: Double?
    }

    /// The judge stage: the `fact_extraction.judge` row when set (`setting`), else the
    /// judge package manifest's `default_switch` (`package`), else `off`
    /// (`default`). `models install` writes `judge_package` and never `judge`,
    /// so an installed package runs only when the setting or its own manifest
    /// turns it on. A judge needs the selector's library, so a judge package
    /// without a selector package is invalid whatever the switch says. The
    /// manifest's defaults are read (`FactJudgeDefaults.declared`) only when
    /// the setting leaves them a say: absent, or `on` (its `default_cut`).
    ///
    /// - Throws: every refusal of reading `config.json` and of the package
    ///   keys (`directory(settingsDirectory:)`); when the judge package is
    ///   configured without `selector_package`; when the `judge` row is
    ///   neither `on` nor `off`; a manifest's defaults refusal; and when the
    ///   effective switch is `on` without `judge_package`.
    static func judgeState(settingsDirectory: URL, preferences: FactChainPreferences) throws -> JudgeState {
        let judge = try packageDirectory(key: "judge_package", settingsDirectory: settingsDirectory)
        if judge != nil, try directory(settingsDirectory: settingsDirectory) == nil {
            throw FactExtractionError.invalidRequest("fact_extraction.judge_package needs fact_extraction.selector_package")
        }
        let setting = try judgeSwitch(preferences)
        let defaults = try judge.flatMap { package in
            setting == .off ? nil : try FactJudgeDefaults.declared(directory: package)
        }
        let (judgeSwitch, source): (FactJudgeSwitch, FactSettingSource) = if let setting { (setting, .setting) }
            else if let declared = defaults?.judgeSwitch { (declared, .package) } else { (.off, .default) }
        guard judgeSwitch == .on else { return JudgeState(judgeSwitch: .off, source: source, package: nil, defaultCut: nil) }
        guard let judge else {
            throw FactExtractionError.invalidRequest("fact_extraction.judge on needs fact_extraction.judge_package")
        }
        return JudgeState(judgeSwitch: .on, source: source, package: judge, defaultCut: defaults?.cut)
    }

    /// The judge package the extractor runs (`judgeState(settingsDirectory:preferences:).package`),
    /// nil while the stage is off.
    ///
    /// - Throws: as `judgeState(settingsDirectory:preferences:)`.
    static func judgeDirectory(settingsDirectory: URL, preferences: FactChainPreferences) throws -> URL? {
        try judgeState(settingsDirectory: settingsDirectory, preferences: preferences).package
    }

    /// An absolute path naming an existing directory, checked here so a missing
    /// package refuses with this text rather than later at the package load.
    private static func packageDirectory(key: String, settingsDirectory: URL) throws -> URL? {
        guard let raw = try value(key: key, settingsDirectory: settingsDirectory) else { return nil }
        var isDirectory: ObjCBool = false
        guard let path = raw as? String, path.hasPrefix("/"), !path.isEmpty,
              FileManager.default.fileExists(atPath: path, isDirectory: &isDirectory), isDirectory.boolValue else {
            throw FactExtractionError.invalidRequest("fact_extraction.\(key) must be an absolute directory")
        }
        return URL(fileURLWithPath: path, isDirectory: true)
    }

    /// `fact_extraction.<key>` from `config.json`, or nil when the file, the
    /// section or the key is absent.
    ///
    /// - Throws: when `config.json` cannot be read; is not well formed
    ///   (`FactJSONKeys.wellFormed`) or does not parse; repeats a key in an object
    ///   (Foundation keeps a repeated key's first value and serde_json its
    ///   last, so parsers would read the switch differently; refused,
    ///   `FactJSONKeys`); or it or `fact_extraction` is not an object.
    private static func value(key: String, settingsDirectory: URL) throws -> Any? {
        let config = settingsDirectory.appendingPathComponent("config.json")
        guard FileManager.default.fileExists(atPath: config.path) else { return nil }
        guard let data = try? Data(contentsOf: config) else {
            throw FactExtractionError.invalidRequest("fact extraction configuration is unreadable")
        }
        // Checked for well-formedness and parsed before the repeat check, so text a parser would
        // read differently, or not at all, is refused before the repeat check can see it.
        guard FactJSONKeys.wellFormed(data), let parsed = try? JSONSerialization.jsonObject(with: data, options: .fragmentsAllowed) else {
            throw FactExtractionError.invalidRequest("fact extraction configuration must be an object")
        }
        guard !FactJSONKeys.hasDuplicate(data) else {
            throw FactExtractionError.invalidRequest("fact extraction configuration repeats a key")
        }
        guard let root = parsed as? [String: Any] else {
            throw FactExtractionError.invalidRequest("fact extraction configuration must be an object")
        }
        guard let rawFact = root["fact_extraction"] else { return nil }
        guard let fact = rawFact as? [String: Any] else {
            throw FactExtractionError.invalidRequest("fact_extraction configuration must be an object")
        }
        return fact[key]
    }
}

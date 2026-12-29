import CryptoKit
import Foundation
import FactExtractionKit
import FactExtractionKitProviders
import GeniusLocusKit

/// The `mootx01 status` lines for the fact chain's stage switches.
public enum FactChainSwitches {
    /// Three lines for the switches, the package paths in `settingsDirectory`
    /// and the stage rows in `preferences`, each with its effective value and
    /// where it came from:
    ///
    /// - `Fact threshold mode: <bins|curves> (<setting|package|default>)`:
    ///   the setting when given, else the installed finder package's router
    ///   config (`router_config.json` beside `selector_package`, checked
    ///   against the package manifest's `router_config_sha256` as activation
    ///   checks it), else bins. With no finder router (no selector, or an
    ///   Arctic package by its manifest's architecture) the mode applies to
    ///   nothing, and the source says so:
    ///   `bins (default; no finder router)`, `curves (setting; no finder router)`.
    /// - `Fact judge: <on|off> (<setting|package|default>[; default cut <c>
    ///   while the floor is unset])`: the setting, else the judge package
    ///   manifest's `default_switch`, else off; the cut is the package's
    ///   `default_cut` when the stage is on and the manifest declares one.
    /// - `Fact quality levels: <report>`: the finder package's report at the
    ///   estate's levels (`FactFinderPackage.qualityLevelReport`): `no level
    ///   map (every kind keeps its bins cut)`, `not applied (curves mode)`, or
    ///   `fallback <kind> <asked> -> <applied|bins cut>, …` (`fallback none`
    ///   when every kind has a rule at its level); `no finder router` without
    ///   a finder package.
    ///
    /// A config or stage row (including the extractor unit) that does not read, parse or validate; a selector manifest the
    /// architecture read refuses (unreadable, not well formed, a repeated key,
    /// no architecture) or whose architecture activation refuses (a v1 package,
    /// an unknown one); or a finder router config that does not match its
    /// manifest, parse or validate, or a level map that the package load would
    /// refuse: each prints every line as `unavailable (<reason>)` with
    /// activation's reason, since fact extraction is then off. Status does not load the package's members or templates or
    /// check install records; the activation does.
    public static func statusLines(settingsDirectory: URL, preferences: FactChainPreferences) -> [String] {
        func unavailable(_ reason: String) -> [String] {
            ["Fact threshold mode: unavailable (\(reason))", "Fact judge: unavailable (\(reason))",
             "Fact quality levels: unavailable (\(reason))"]
        }
        let selector: URL?, judge: ArcticSelectorConfiguration.JudgeState, setting: FactRouterThresholdMode?
        let levels: [String: Int]
        do {
            selector = try ArcticSelectorConfiguration.directory(settingsDirectory: settingsDirectory)
            judge = try ArcticSelectorConfiguration.judgeState(settingsDirectory: settingsDirectory, preferences: preferences)
            setting = try ArcticSelectorConfiguration.thresholdMode(preferences)
            _ = try preferences.extractorUnit()
            levels = try ArcticSelectorConfiguration.qualityLevels(preferences)
        } catch { return unavailable(reason(error)) }
        var mode = setting ?? .bins
        var source = (setting == nil ? FactSettingSource.default : .setting).rawValue + "; no finder router"
        var quality = "no finder router"
        if let selector {
            // The architecture read activation starts from, mapped as activation maps it
            // (`ProcessModelRuntime.extractor`): the finder router, the Arctic selector (no router), or the
            // refusal activation gives.
            do {
                switch try SelectorTemplatePackage.architecture(directory: selector) {
                case FactFinderPackage.architectureName:
                    let (data, levelMapPin) = try routerData(selector: selector)
                    let parsed = try FactRouterConfig(data: data, thresholdMode: setting)
                    mode = parsed.mode; source = parsed.modeSource.rawValue
                    // The level map as the package load reads it, after the router, with its refusal.
                    let map = try FactFinderPackage.levelMap(directory: selector, pinned: levelMapPin, router: parsed)
                    let resolution = map?.resolve(levels: levels, config: parsed)
                        ?? FactLevelResolution.unmapped(levels: levels, config: parsed)
                    quality = FactFinderPackage.qualityLevelReport(levelMap: map, mode: parsed.mode, resolution: resolution)
                case "arctic-cls-multihead-v1": break
                case SelectorTemplatePackage.gliclassV1Architecture: return unavailable(SelectorTemplatePackage.gliclassV1Refusal)
                case SelectorTemplatePackage.findersV1Architecture: return unavailable(SelectorTemplatePackage.findersV1Refusal)
                default: return unavailable("unsupported selector architecture")
                }
            } catch { return unavailable(reason(error)) }
        }
        return ["Fact threshold mode: \(mode.rawValue) (\(source))",
                "Fact judge: \(judge.judgeSwitch.rawValue) (\(judge.source.rawValue)"
                    + (judge.defaultCut.map { "; default cut \(GeniusLocusKit.factConfidenceFloorText($0)) while the floor is unset" } ?? "") + ")",
                "Fact quality levels: \(quality)"]
    }

    /// The finder package's `router_config.json` bytes, pinned by its
    /// manifest's `router_config_sha256`, and the manifest's
    /// `level_map_sha256` pin when it has one (status calls it after the
    /// architecture read names a finder package), in the package load's order
    /// with its texts (`FactFinderPackage`): a manifest that does not read,
    /// is not well formed (`FactJSONKeys.wellFormed`), does not parse,
    /// repeats a key, names no `router_config_sha256` or a `level_map_sha256`
    /// that is neither a string nor null (null is no pin, as the package load
    /// reads it) is "invalid finder package manifest"; a router
    /// config that does not read or match is "invalid finder router".
    private static func routerData(selector: URL) throws -> (router: Data, levelMapPin: String?) {
        guard let manifestData = try? Data(contentsOf: selector.appendingPathComponent("selector_manifest.json")),
              FactJSONKeys.wellFormed(manifestData),
              let manifest = (try? JSONSerialization.jsonObject(with: manifestData)) as? [String: Any],
              !FactJSONKeys.hasDuplicate(manifestData),
              let pinned = manifest["router_config_sha256"] as? String,
              // As the package load decodes it (an optional string): absent or null is no pin.
              manifest["level_map_sha256"] == nil || manifest["level_map_sha256"] is NSNull
                || manifest["level_map_sha256"] is String
        else { throw FactExtractionError.invalidRequest("invalid finder package manifest") }
        guard let router = try? Data(contentsOf: selector.appendingPathComponent("router_config.json")),
              SHA256.hash(data: router).map({ String(format: "%02x", $0) }).joined() == pinned
        else { throw FactExtractionError.invalidRequest("invalid finder router") }
        return (router, manifest["level_map_sha256"] as? String)
    }

    /// A refusal's message:
    /// the text a `FactExtractionError` carries, else the error's description.
    /// This file builds on every platform, so it does not reach for the
    /// macOS-only `ProcessModelRuntime.refusalReason`.
    static func reason(_ error: any Error) -> String {
        guard let error = error as? FactExtractionError else { return "\(error)" }
        switch error {
        case .unavailable(let reason), .invalidRequest(let reason), .inferenceFailed(let reason),
             .malformedResponse(let reason), .needsSubdivision(let reason), .timedOut(let reason): return reason
        }
    }
}

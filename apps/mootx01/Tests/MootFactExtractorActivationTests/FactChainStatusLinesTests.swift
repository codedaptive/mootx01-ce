import CryptoKit
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
@testable import GeniusLocusKit
import MootProductIdentity
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

/// Matches the Rust port line for line: one line per switch, naming its effective value and where it came from.
@Test("Status names each switch with its effective value and where it came from")
func factChainStatusLinesNameEachSwitchAndItsSource() throws {
    let directory = FileManager.default.temporaryDirectory.appendingPathComponent("fact-status-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: directory) }
    let selector = directory.appendingPathComponent("selector"), judge = directory.appendingPathComponent("judge")
    try FileManager.default.createDirectory(at: selector, withIntermediateDirectories: true)
    try FileManager.default.createDirectory(at: judge, withIntermediateDirectories: true)
    let judgeManifest = judge.appendingPathComponent("judge_manifest.json")
    try Data(#"{"schema_version":2}"#.utf8).write(to: judgeManifest)
    // The package paths go to config.json, the switches to the preferences rows.
    var prefs = FactChainPreferences.unset
    func write(_ fact: [String: Any]) throws {
        var file = fact
        prefs = FactChainPreferences.splitting(&file)
        try JSONSerialization.data(withJSONObject: ["fact_extraction": file]).write(to: directory.appendingPathComponent("config.json"))
    }
    func lines() -> [String] { FactChainSwitches.statusLines(settingsDirectory: directory, preferences: prefs) }
    func sha(_ data: Data) -> String { SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined() }
    /// The router config, pinned by the manifest unless `pinned` says otherwise.
    func place(_ router: [String: Any], pinned: String? = nil) throws {
        let data = try JSONSerialization.data(withJSONObject: router)
        try data.write(to: selector.appendingPathComponent("router_config.json"))
        try JSONSerialization.data(withJSONObject: ["architecture": "kgf-finders-v2", "router_config_sha256": pinned ?? sha(data)])
            .write(to: selector.appendingPathComponent("selector_manifest.json"))
    }
    // No config at all: both defaults, and no finder router for the mode to apply to.
    #expect(lines() == ["Fact threshold mode: bins (default; no finder router)", "Fact judge: off (default)", "Fact quality levels: no finder router"])
    // The selector's architecture decides, as at activation: none readable, a v1 or unknown one, refused.
    let selectorManifest = selector.appendingPathComponent("selector_manifest.json")
    try write(["selector_package": selector.path])
    #expect(lines() == ["Fact threshold mode: unavailable (selector manifest is unreadable)",
                        "Fact judge: unavailable (selector manifest is unreadable)",
                        "Fact quality levels: unavailable (selector manifest is unreadable)"])
    for (architecture, reason) in [("kgf-finders-v1", SelectorTemplatePackage.findersV1Refusal),
                                   ("gliclass-template-selector-v1", SelectorTemplatePackage.gliclassV1Refusal),
                                   ("unknown-selector-v9", "unsupported selector architecture")] {
        try JSONSerialization.data(withJSONObject: ["architecture": architecture]).write(to: selectorManifest)
        #expect(lines() == ["Fact threshold mode: unavailable (\(reason))", "Fact judge: unavailable (\(reason))", "Fact quality levels: unavailable (\(reason))"])
    }
    // An Arctic selector has no finder router.
    try JSONSerialization.data(withJSONObject: ["architecture": "arctic-cls-multihead-v1"]).write(to: selectorManifest)
    // The defaults installed (an Arctic selector here, and a judge package): still off.
    try write(["selector_package": selector.path, "judge_package": judge.path])
    #expect(lines() == ["Fact threshold mode: bins (default; no finder router)", "Fact judge: off (default)", "Fact quality levels: no finder router"])
    // A setting with no router to apply to says so.
    try write(["selector_package": selector.path, "threshold_mode": "curves"])
    #expect(lines() == ["Fact threshold mode: curves (setting; no finder router)", "Fact judge: off (default)", "Fact quality levels: no finder router"])
    // A finder package's router config states the mode: the package.
    let fixture = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
        .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
        .appendingPathComponent("packages/kits/FactExtractionKit/Tests/Conformance/kgf_router_config_v2.json")
    var router = try #require(try JSONSerialization.jsonObject(with: Data(contentsOf: fixture)) as? [String: Any])
    router["threshold_mode"] = "curves"
    try place(router)
    try write(["selector_package": selector.path, "judge_package": judge.path])
    #expect(lines() == ["Fact threshold mode: curves (package)", "Fact judge: off (default)", "Fact quality levels: no level map (every kind keeps its bins cut)"])
    // The settings override and are named as such.
    try write(["selector_package": selector.path, "judge_package": judge.path, "judge": "on", "threshold_mode": "bins"])
    #expect(lines() == ["Fact threshold mode: bins (setting)", "Fact judge: on (setting)", "Fact quality levels: no level map (every kind keeps its bins cut)"])
    try write(["selector_package": selector.path, "judge_package": judge.path, "judge": "off"])
    #expect(lines() == ["Fact threshold mode: curves (package)", "Fact judge: off (setting)", "Fact quality levels: no level map (every kind keeps its bins cut)"])
    // A judge package that declares its default: on from the package, with its cut.
    try Data(#"{"schema_version":2,"default_switch":"on","default_cut":0.2}"#.utf8).write(to: judgeManifest)
    try write(["selector_package": selector.path, "judge_package": judge.path])
    #expect(lines() == ["Fact threshold mode: curves (package)",
                        "Fact judge: on (package; default cut 0.2 while the floor is unset)",
                        "Fact quality levels: no level map (every kind keeps its bins cut)"])
    try Data(#"{"schema_version":2}"#.utf8).write(to: judgeManifest)
    // A damaged selector manifest prints the reason activation gives: the architecture read's refusal first
    // (not well formed, a repeated key, no architecture), then the package load's (no pin).
    let manifestURL = selector.appendingPathComponent("selector_manifest.json")
    for (text, reason) in [(#"{"architecture":"kgf-finders-v2","router_config_sha256":"a","router_config_sha256":"b"}"#,
                            "selector manifest repeats a key"),
                           ("{}", "selector manifest names no architecture"),
                           ("\u{FEFF}{}", "selector manifest is not JSON"),
                           (#"{"architecture":"kgf-finders-v2"}"#, "invalid finder package manifest")] {
        try Data(text.utf8).write(to: manifestURL)
        #expect(lines() == ["Fact threshold mode: unavailable (\(reason))", "Fact judge: unavailable (\(reason))", "Fact quality levels: unavailable (\(reason))"], "\(text)")
    }
    // A router config its manifest does not pin is refused, as activation refuses it.
    try place(router, pinned: String(repeating: "0", count: 64))
    #expect(lines() == ["Fact threshold mode: unavailable (invalid finder router)", "Fact judge: unavailable (invalid finder router)", "Fact quality levels: unavailable (invalid finder router)"])
    // A router config that cannot run the effective mode, or a refused setting, is unavailable.
    var groups = try #require(router["groups"] as? [String: [String: Any]])
    groups["fact"]?.removeValue(forKey: "curves")
    router["groups"] = groups
    try place(router)
    #expect(lines() == ["Fact threshold mode: unavailable (finder router curves mode needs groups.fact.curves)",
                        "Fact judge: unavailable (finder router curves mode needs groups.fact.curves)",
                        "Fact quality levels: unavailable (finder router curves mode needs groups.fact.curves)"])
    try write(["selector_package": selector.path, "judge": "on"])
    #expect(lines() == ["Fact threshold mode: unavailable (fact_extraction.judge on needs fact_extraction.judge_package)",
                        "Fact judge: unavailable (fact_extraction.judge on needs fact_extraction.judge_package)",
                        "Fact quality levels: unavailable (fact_extraction.judge on needs fact_extraction.judge_package)"])
    // A package directory that does not exist.
    try write(["selector_package": directory.appendingPathComponent("absent").path])
    #expect(lines() == ["Fact threshold mode: unavailable (fact_extraction.selector_package must be an absolute directory)",
                        "Fact judge: unavailable (fact_extraction.selector_package must be an absolute directory)",
                        "Fact quality levels: unavailable (fact_extraction.selector_package must be an absolute directory)"])
}

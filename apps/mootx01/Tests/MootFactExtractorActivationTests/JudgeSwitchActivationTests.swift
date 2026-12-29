#if os(macOS) && canImport(CoreAI)
import CryptoKit
import FactExtractionKit
import FactExtractionKitProviders
import Foundation
@testable import GeniusLocusKit
import ModelRuntimeKit
import Testing
@testable import MootFactExtractorActivation
@testable import Mootx01TestSupport

/// Cross-port contract: with the judge off, the identity is the finders' formula, and a judge package that activates through the selected runtime joins the identity.
@Test("Through the product builder: a judge package that declares no default is off and scores nothing, on runs it, a declared default_switch runs it with its cut; a threshold setting that changes the mode joins the identity")
func theJudgeSwitchGatesTheInstalledJudge() throws {
    let selector = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: selector) }
    let (tiny, executable) = try tinyAssets(in: selector)
    let tokenizer = selector.appendingPathComponent("tokenizer.json")
    let package = try FactFinderPackage(directory: selector, runtime: "gliclass-coreai")
    let judge = try judgePackage(templateSHA256: package.templateSHA256)
    defer { try? FileManager.default.removeItem(at: judge) }
    let settings = FileManager.default.temporaryDirectory.appendingPathComponent("judge-switch-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: settings, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: settings) }
    var logged: [String] = []
    func build(_ extra: [String: Any]) throws -> SelectedTinyFactExtractor? {
        var fact: [String: Any] = ["coreai_asset": tiny.path, "coreai_tokenizer": tokenizer.path, "model_version": "test",
                                   "selector_package": selector.path, "judge_package": judge.path].merging(extra) { $1 }
        // The switches are estate preferences rows; the package paths stay in config.json.
        let preferences = FactChainPreferences.splitting(&fact)
        try JSONSerialization.data(withJSONObject: ["fact_extraction": fact]).write(to: settings.appendingPathComponent("config.json"))
        let lines = LockedLines()
        let built = FactExtractorBuilder.build(masterSetting: .on, extractorSetting: .nuextract, settingsDirectory: settings,
                                               preferences: preferences, executableURL: executable, log: { lines.append($0) })
        logged = lines.all
        return built as? SelectedTinyFactExtractor
    }
    let plain = try #require(try ProcessModelRuntime.extractor(assetURL: tiny, tokenizerURL: tokenizer,
        modelVersion: "test", selectorDirectory: selector) as? SelectedTinyFactExtractor)
    // The defaults: the judge package installed, no switch. No judge stage, so no candidate is ever
    // judged (every one keeps 0.5), and the identity is the judge-off formula.
    let defaults = try #require(try build([:]))
    #expect(defaults.judge == nil)
    #expect(defaults.executionIdentity == plain.executionIdentity)
    #expect(try #require(try build(["judge": "off"])).judge == nil)
    // On: the installed package scores through the runtime, and joins the identity.
    let on = try #require(try build(["judge": "on"]))
    #expect(on.judge is RuntimeFactJudge)
    let manifestSHA = FinderPackageFixture.sha(try Data(contentsOf: judge.appendingPathComponent("judge_manifest.json")))
    #expect(on.executionIdentity == plain.executionIdentity! + ":judge:" + manifestSHA)
    // On without a package, or a value that is neither, leaves extraction off with the reason logged.
    try JSONSerialization.data(withJSONObject: ["fact_extraction": ["coreai_asset": tiny.path, "coreai_tokenizer": tokenizer.path,
        "selector_package": selector.path]]).write(to: settings.appendingPathComponent("config.json"))
    let lines = LockedLines()
    #expect(FactExtractorBuilder.build(masterSetting: .on, extractorSetting: .nuextract, settingsDirectory: settings,
                                       preferences: FactChainPreferences(rows: [.factJudge: "on"]),
                                       executableURL: executable, log: { lines.append($0) }) == nil)
    #expect(lines.all.contains { $0.contains("fact_extraction.judge on needs fact_extraction.judge_package") })
    #expect(try build(["judge": "yes"]) == nil)
    #expect(logged.contains { $0.contains("fact_extraction.judge must be on or off") })
    // The threshold mode: a setting equal to the package's (bins) changes nothing; one that differs
    // routes in that mode and joins the identity, so switching it re-extracts.
    #expect(try #require(try build(["threshold_mode": "bins"])).executionIdentity == plain.executionIdentity)
    let curves = try #require(try build(["threshold_mode": "curves"]))
    #expect(curves.executionIdentity == plain.executionIdentity! + ":threshold_mode:curves")
    #expect(curves.spec == plain.spec)
    #expect(try build(["threshold_mode": "learned"]) == nil)
    #expect(logged.contains { $0.contains("fact_extraction.threshold_mode must be bins or curves") })
    // A package that declares `default_switch: on` and `default_cut: 0.2` (the chosen judge): with no
    // setting it runs, and its cut is the floor while the estate sets none; the setting off still wins.
    let chosen = try judgePackage(templateSHA256: package.templateSHA256, defaults: ["default_switch": "on", "default_cut": 0.2])
    defer { try? FileManager.default.removeItem(at: chosen) }
    let fromPackage = try #require(try build(["judge_package": chosen.path]))
    #expect(fromPackage.judge is RuntimeFactJudge)
    #expect(fromPackage.defaultConfidenceFloor == 0.2)
    let chosenSHA = FinderPackageFixture.sha(try Data(contentsOf: chosen.appendingPathComponent("judge_manifest.json")))
    #expect(fromPackage.executionIdentity == plain.executionIdentity! + ":judge:" + chosenSHA)
    let chosenOff = try #require(try build(["judge_package": chosen.path, "judge": "off"]))
    #expect(chosenOff.judge == nil && chosenOff.defaultConfidenceFloor == nil)
    #expect(chosenOff.executionIdentity == plain.executionIdentity)
    // The stand-in, which declares nothing, has no cut even when turned on.
    #expect(on.defaultConfidenceFloor == nil)
}
#endif

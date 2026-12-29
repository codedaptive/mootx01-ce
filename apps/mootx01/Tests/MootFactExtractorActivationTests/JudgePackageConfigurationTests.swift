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

@Test("The judge runs when its switch is on: the setting, else the package's default_switch, else off; on without a package refused")
func judgePackageConfigurationIsExplicit() throws {
    let directory = FileManager.default.temporaryDirectory.appendingPathComponent("judge-config-\(UUID().uuidString)")
    defer { try? FileManager.default.removeItem(at: directory) }
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    let config = directory.appendingPathComponent("config.json")
    // The package paths go to config.json, the switch to the preferences rows.
    var prefs = FactChainPreferences.unset
    func write(_ fact: [String: Any]) throws {
        var file = fact
        prefs = FactChainPreferences.splitting(&file)
        try JSONSerialization.data(withJSONObject: ["fact_extraction": file]).write(to: config)
    }
    func judge() throws -> URL? { try ArcticSelectorConfiguration.judgeDirectory(settingsDirectory: directory, preferences: prefs) }
    let selectorPath = directory.appendingPathComponent("selector").path, judgePath = directory.appendingPathComponent("judge").path
    for path in [selectorPath, judgePath] { try FileManager.default.createDirectory(atPath: path, withIntermediateDirectories: true) }
    let manifest = URL(fileURLWithPath: judgePath).appendingPathComponent("judge_manifest.json")
    // A judge manifest that declares no defaults (the stand-in heads).
    try Data(#"{"schema_version":2}"#.utf8).write(to: manifest)
    func state() throws -> ArcticSelectorConfiguration.JudgeState {
        try ArcticSelectorConfiguration.judgeState(settingsDirectory: directory, preferences: prefs)
    }
    #expect(try judge() == nil)
    #expect(try ArcticSelectorConfiguration.judgeSwitch(prefs) == nil)
    try write(["selector_package": selectorPath])
    #expect(try judge() == nil)
    // The defaults: a judge package installed and no switch is the judge off, its package unused.
    let installed: [String: Any] = ["selector_package": selectorPath, "judge_package": judgePath]
    try write(installed)
    #expect(try judge() == nil)
    try write(installed.merging(["judge": "off"]) { $1 })
    #expect(try judge() == nil)
    #expect(try ArcticSelectorConfiguration.judgeSwitch(prefs) == .off)
    // On runs the installed package.
    try write(installed.merging(["judge": "on"]) { $1 })
    #expect(try judge()?.path == judgePath)
    #expect(try ArcticSelectorConfiguration.judgeSwitch(prefs) == .on)
    // On without a package is refused, and so is any other value.
    try write(["selector_package": selectorPath, "judge": "on"])
    #expect(throws: FactExtractionError.invalidRequest("fact_extraction.judge on needs fact_extraction.judge_package")) { try judge() }
    for invalid: Any in ["ON", true, NSNull(), ""] {
        try write(installed.merging(["judge": invalid]) { $1 })
        #expect(throws: FactExtractionError.invalidRequest("fact_extraction.judge must be on or off")) { try judge() }
    }
    // A package that declares `default_switch: on` and `default_cut: 0.2` (the chosen judge): on from the
    // package, with its cut; the setting still wins both ways, and `on` keeps the package's cut.
    try Data(#"{"schema_version":2,"default_switch":"on","default_cut":0.2}"#.utf8).write(to: manifest)
    let judgeURL = URL(fileURLWithPath: judgePath, isDirectory: true)
    try write(installed)
    #expect(try state() == .init(judgeSwitch: .on, source: .package, package: judgeURL, defaultCut: 0.2))
    try write(installed.merging(["judge": "off"]) { $1 })
    #expect(try state() == .init(judgeSwitch: .off, source: .setting, package: nil, defaultCut: nil))
    try write(installed.merging(["judge": "on"]) { $1 })
    #expect(try state() == .init(judgeSwitch: .on, source: .setting, package: judgeURL, defaultCut: 0.2))
    // -0 reads as +0, so the floor and the status text are one value.
    try Data(#"{"schema_version":2,"default_switch":"on","default_cut":-0.0}"#.utf8).write(to: manifest)
    let zero = try #require(try state().defaultCut)
    #expect(zero == 0 && zero.sign == .plus)
    // A long cut is read to the correctly rounded double, bit for bit.
    for (literal, bits) in [("0.005730759585157365", UInt64(0x3f7779230ffde89b)), ("0.029558092882210586", UInt64(0x3f9e447a090b7e87))] {
        try Data((#"{"schema_version":2,"default_switch":"on","default_cut":"# + literal + "}").utf8).write(to: manifest)
        #expect(try #require(try state().defaultCut).bitPattern == bits, "\(literal)")
    }
    // A package that declares off is off from the package; a cut alone does not turn it on.
    try Data(#"{"schema_version":2,"default_switch":"off","default_cut":0.3}"#.utf8).write(to: manifest)
    try write(installed)
    #expect(try state() == .init(judgeSwitch: .off, source: .package, package: nil, defaultCut: nil))
    try Data(#"{"schema_version":2,"default_cut":0.3}"#.utf8).write(to: manifest)
    #expect(try state() == .init(judgeSwitch: .off, source: .default, package: nil, defaultCut: nil))
    // Declared values out of rule refuse, naming the field; an unreadable manifest refuses too.
    for (text, reason) in [(#"{"default_switch":"yes"}"#, "judge manifest default_switch must be on or off"),
                           (#"{"default_switch":true}"#, "judge manifest default_switch must be on or off"),
                           (#"{"default_cut":1.5}"#, "judge manifest default_cut must be a number from 0 to 1"),
                           (#"{"default_cut":-0.1}"#, "judge manifest default_cut must be a number from 0 to 1"),
                           (#"{"default_cut":true}"#, "judge manifest default_cut must be a number from 0 to 1"),
                           (#"{"default_cut":"0.2"}"#, "judge manifest default_cut must be a number from 0 to 1"),
                           // Zero written with an exponent is not well formed (JSONDecoder refuses some forms).
                           (#"{"default_switch":"on","default_cut":0e1}"#, "judge manifest is invalid"),
                           ("[]", "judge manifest is invalid"),
                           (#"{"default_switch":"off","default_switch":"on"}"#, "judge manifest is invalid"),
                           // Refused by the JSON rules though Foundation reads some of it: a byte-order mark, a trailing comma,
                           // nesting past the shared limit. Refused, so the judge is never turned on.
                           ("\u{FEFF}" + #"{"schema_version":2,"default_switch":"on"}"#, "judge manifest is invalid"),
                           (#"{"schema_version":2,"default_switch":"on",}"#, "judge manifest is invalid"),
                           (#"{"default_switch":"on","x":"# + String(repeating: "[", count: FactJSONKeys.maximumNesting)
                                + String(repeating: "]", count: FactJSONKeys.maximumNesting) + "}", "judge manifest is invalid")] {
        try Data(text.utf8).write(to: manifest)
        #expect(throws: FactExtractionError.invalidRequest(reason)) { try state() }
    }
    try FileManager.default.removeItem(at: manifest)
    #expect(throws: FactExtractionError.invalidRequest("judge manifest is unreadable")) { try state() }
    // With the setting off the manifest is not read, so it cannot refuse the config.
    try write(installed.merging(["judge": "off"]) { $1 })
    #expect(try judge() == nil)
    try Data(#"{"schema_version":2}"#.utf8).write(to: manifest)
    // A judge package without a selector is refused whatever the switch says.
    for fact: [String: Any] in [["judge_package": judgePath], ["judge_package": judgePath, "judge": "off"],
                                ["judge_package": judgePath, "judge": "on"]] {
        try write(fact)
        #expect(throws: FactExtractionError.invalidRequest("fact_extraction.judge_package needs fact_extraction.selector_package")) {
            try judge()
        }
    }
    for invalid: Any in ["relative/judge", false, NSNull(), "", directory.appendingPathComponent("absent").path] {
        try write(["selector_package": selectorPath, "judge_package": invalid, "judge": "on"])
        #expect(throws: FactExtractionError.invalidRequest("fact_extraction.judge_package must be an absolute directory")) { try judge() }
    }
}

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

/// Records every Jev request; the builder test never extracts, so it must see none.
private actor CountingJevTransport: JevTransport {
    private(set) var requests = 0
    func post(body: Data, bearer: String) async throws -> JevHTTPResponse {
        requests += 1
        throw JevJudgeFailure.offline
    }
}

@Test("Through the product builder: the Jev judge is off by default, wraps the judge stage only when the switch is on and a key is set, never joins the identity, and a switch row that names nothing leaves it off")
func theJevSwitchGatesTheCloudJudge() async throws {
    let selector = try FinderPackageFixture.make()
    defer { try? FileManager.default.removeItem(at: selector) }
    let (tiny, executable) = try tinyAssets(in: selector)
    let tokenizer = selector.appendingPathComponent("tokenizer.json")
    let package = try FactFinderPackage(directory: selector, runtime: "gliclass-coreai")
    let judge = try judgePackage(templateSHA256: package.templateSHA256)
    defer { try? FileManager.default.removeItem(at: judge) }
    let settings = FileManager.default.temporaryDirectory.appendingPathComponent("jev-switch-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: settings, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: settings) }
    try JSONSerialization.data(withJSONObject: ["fact_extraction": ["coreai_asset": tiny.path, "coreai_tokenizer": tokenizer.path,
        "model_version": "test", "selector_package": selector.path, "judge_package": judge.path]])
        .write(to: settings.appendingPathComponent("config.json"))
    // A canned stand-in for a TypeSafe key.
    let cannedKey = "fixture-jev-key-NOT-REAL-7f3a9c"
    let transport = CountingJevTransport()
    let lines = LockedLines()
    func build(_ rows: [EstatePreferenceRow: String]) throws -> SelectedTinyFactExtractor {
        try #require(FactExtractorBuilder.build(masterSetting: .on, extractorSetting: .nuextract, settingsDirectory: settings,
            preferences: FactChainPreferences(rows: rows), executableURL: executable, log: { lines.append($0) },
            jevTransport: transport, jevKeySource: { (try? FactChainPreferences(rows: rows).jevKey()) ?? nil })
            as? SelectedTinyFactExtractor)
    }
    let plain = try build([:])
    #expect(plain.judge == nil)
    for rows: [EstatePreferenceRow: String] in [[.jevJudgeKey: cannedKey], [.jevJudgeKey: cannedKey, .jevJudgeSwitch: "off"],
                                                [.jevJudgeSwitch: "on"]] {
        #expect(try build(rows).judge == nil, "\(rows.keys)")
    }
    // On with a key: Jev is the judge stage (over no local judge here), and the identity is unchanged.
    let jev = try build([.jevJudgeKey: cannedKey, .jevJudgeSwitch: "on"])
    #expect(jev.judge is JevFactJudge)
    #expect(jev.executionIdentity == plain.executionIdentity)
    // With the local judge on too, Jev wraps it; the identity is the local judge's.
    let local = try build([.factJudge: "on"])
    let both = try build([.factJudge: "on", .jevJudgeKey: cannedKey, .jevJudgeSwitch: "on"])
    #expect(local.judge is RuntimeFactJudge && both.judge is JevFactJudge)
    #expect(both.executionIdentity == local.executionIdentity)
    // A switch row that names nothing: Jev stays off, the reason logged without the key.
    #expect(try build([.jevJudgeKey: cannedKey, .jevJudgeSwitch: "maybe"]).judge == nil)
    // No live key source: no Jev judge, so no key is held that turning the switch off could not stop.
    let unrevocable = try #require(FactExtractorBuilder.build(masterSetting: .on, extractorSetting: .nuextract,
        settingsDirectory: settings, preferences: FactChainPreferences(rows: [.jevJudgeKey: cannedKey, .jevJudgeSwitch: "on"]),
        executableURL: executable, log: { lines.append($0) }, jevTransport: transport) as? SelectedTinyFactExtractor)
    #expect(unrevocable.judge == nil)
    #expect(lines.all.contains { $0.contains("the Jev judge stays off") })
    #expect(!lines.all.contains { $0.contains(cannedKey) })
    // Building never sends anything.
    #expect(await transport.requests == 0)
}
#endif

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

/// Cross-port contract: the quality levels reach the finder package, and the identity moves only when a kind's applied rule does.
@Test("Through the product builder: the quality levels reach the finder package, the fallback is logged once, the identity moves only when a kind's applied rule does, and a level row that names nothing turns extraction off")
func theQualityLevelsReachTheFinders() throws {
    let selector = try FinderPackageFixture.make(levelMap: true)
    defer { try? FileManager.default.removeItem(at: selector) }
    let (tiny, executable) = try tinyAssets(in: selector)
    let tokenizer = selector.appendingPathComponent("tokenizer.json")
    let settings = FileManager.default.temporaryDirectory.appendingPathComponent("quality-levels-\(UUID().uuidString)")
    try FileManager.default.createDirectory(at: settings, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: settings) }
    var logged: [String] = []
    func build(_ levels: [String: String]) throws -> SelectedTinyFactExtractor? {
        var fact: [String: Any] = ["coreai_asset": tiny.path, "coreai_tokenizer": tokenizer.path, "model_version": "test",
                                   "selector_package": selector.path, "levels": levels]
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
    // The default levels: age at its 90 rule, event unmapped; reported once, and the identity is the plain one.
    let defaults = try #require(try build([:]))
    #expect(defaults.executionIdentity == plain.executionIdentity)
    #expect(logged.filter { $0.hasPrefix("mootx01: fact quality levels:") } == ["mootx01: fact quality levels: fallback event 90 -> bins cut"])
    // 95 falls back to 90: the same rule, so the identity does not move; the fallback is logged.
    #expect(try #require(try build(["age": "95"])).executionIdentity == plain.executionIdentity)
    #expect(logged.contains("mootx01: fact quality levels: fallback age 95 -> 90, event 90 -> bins cut"))
    // 80 has its own rule: the identity names it, so changing the level re-extracts.
    #expect(try #require(try build(["age": "80"])).executionIdentity == plain.executionIdentity! + ":quality_levels:age=80")
    // 75: nothing at or looser, the bins cut.
    #expect(try #require(try build(["age": "75"])).executionIdentity == plain.executionIdentity! + ":quality_levels:age=bins")
    // A stored level that names nothing: extraction off, the reason logged.
    #expect(try build(["age": "70"]) == nil)
    #expect(logged.contains { $0.contains("fact_extraction.level.age must be 95, 90, 85, 80 or 75") })
}
#endif

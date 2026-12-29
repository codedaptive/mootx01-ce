#if os(macOS) && canImport(CoreAI)
import Foundation
import LatticeLib
import Testing
@testable import MootFactExtractorActivation

@Suite struct LatticeScorerBuilderLiveTests {
    private static let settings = ProcessInfo.processInfo.environment["MOOT_CLASSIFIER_SETTINGS"]
        .map { URL(fileURLWithPath: $0, isDirectory: true) }
    private static let classifierInstalled: Bool = {
        guard let settings,
              let data = try? Data(contentsOf: settings.appendingPathComponent("config.json")),
              let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
              let fact = root["fact_extraction"] as? [String: Any],
              let asset = fact["classifier_coreai_asset"] as? String else { return false }
        return FileManager.default.fileExists(atPath: asset)
    }()

    @Test(.enabled(if: classifierInstalled,
                   "Set MOOT_CLASSIFIER_SETTINGS to settings with an installed classifier_coreai_asset"))
    func nativeConfiguredClassifierScoresTexts() async throws {
        let settings = try #require(Self.settings)
        let activation = try #require(LatticeScorerBuilder.build(settingsDirectory: settings,
            executableURL: try productBinary(), mootai: ProcessModelRuntime.MootAIChildSlot()))
        let current = try #require(activation.catalog.labels.first).code
        let texts = [
            "Alice was born in 1990 in Lyon and moved to Toronto in 2015.",
            "The patient should not take more than 25 mg before breakfast.",
            "Our quarterly revenue rose 12 percent on strong cloud sales."
        ]
        var scored = 0
        for (index, text) in texts.enumerated() {
            let request = LatticeScoreRequest(sourceRevision: "live-\(index)", text: text,
                currentCode: current, catalog: activation.catalog, keep: 3,
                workBudget: activation.catalog.labels.count)
            if try await activation.scorer.score(request: request).disposition == .scored { scored += 1 }
        }
        #expect(scored == 3)
    }
}
#endif

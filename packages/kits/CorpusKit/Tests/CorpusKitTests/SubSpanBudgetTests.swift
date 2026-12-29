import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitProviders
import SynapseKit
import EngramLib

// MARK: - §7: SubSpanBudget — the work bound
@Suite("§7 SubSpanBudget — the work bound", .serialized, .scratchDirectory)
struct SubSpanBudgetTests {
    @Test("the defaults are the documented bound") func defaults() {
        #expect(SubSpanBudget.default.maxRecordBytes == 16_384)
        #expect(SubSpanBudget.default.maxWindows == 1_024)
    }

    @Test("the window budget stops the walk in the caller's order and names the unscored")
    func windowBudgetStopsTheWalk() async {
        let source = SubSpanRangesTests.MapContentSource(backing: [
            "c1": makeRecord("c1", Self.eightTokens),
            "c2": makeRecord("c2", Self.eightTokens),
            "c3": makeRecord("c3", Self.eightTokens),
        ])
        let provider = CountingRoutingProvider()
        let outcome = await SubSpanScoring.score(
            query: "target", candidateIDs: ["c1", "c2", "c3"],
            source: source, provider: provider, windowTokens: 4, overlapTokens: 0,
            budget: SubSpanBudget(maxRecordBytes: 16_384, maxWindows: 3))
        // c1 takes two windows, c2 one (partial, still scored), c3 none.
        #expect(outcome.windowsEmbedded == 3)
        #expect(outcome.truncated, "the aggregate budget stopped the walk")
        #expect(outcome.unscoredIDs == ["c3"])
        #expect(outcome.scores["c1"] != nil)
        #expect(outcome.scores["c2"] != nil, "a partially embedded candidate is scored over its windows")
        #expect(outcome.scores["c3"] == nil)
        #expect(provider.calls == 1 + 3, "one query embedding plus exactly maxWindows sub-span embeddings")

        // The caller's order decides who the budget reaches: reversed, c3 wins.
        let reversed = await SubSpanScoring.score(
            query: "target", candidateIDs: ["c3", "c1"],
            source: source, provider: CountingRoutingProvider(), windowTokens: 4, overlapTokens: 0,
            budget: SubSpanBudget(maxRecordBytes: 16_384, maxWindows: 1))
        #expect(reversed.scores["c3"] != nil)
        #expect(reversed.unscoredIDs == ["c1"])
        #expect(reversed.truncated)
    }

    @Test("a window budget that covers every window does not truncate")
    func windowBudgetCoversEverything() async {
        let source = SubSpanRangesTests.MapContentSource(backing: [
            "c1": makeRecord("c1", Self.eightTokens),
            "c2": makeRecord("c2", Self.eightTokens),
        ])
        let outcome = await SubSpanScoring.score(
            query: "target", candidateIDs: ["c1", "c2"],
            source: source, provider: CountingRoutingProvider(), windowTokens: 4, overlapTokens: 0,
            budget: SubSpanBudget(maxRecordBytes: 16_384, maxWindows: 4))
        #expect(outcome.windowsEmbedded == 4)
        #expect(!outcome.truncated)
        #expect(outcome.unscoredIDs.isEmpty)
        #expect(outcome.scores.count == 2)
    }

    @Test("the record byte cap bounds the windows one record produces")
    func recordByteCap() async {
        let source = SubSpanRangesTests.MapContentSource(backing: ["c1": makeRecord("c1", Self.eightTokens)])
        // "target a" is 8 bytes: one token window instead of two.
        let outcome = await SubSpanScoring.score(
            query: "target", candidateIDs: ["c1"],
            source: source, provider: CountingRoutingProvider(), windowTokens: 4, overlapTokens: 0,
            budget: SubSpanBudget(maxRecordBytes: 8, maxWindows: 1_024))
        #expect(outcome.windowsEmbedded == 1, "the cap left one window")
        #expect(!outcome.truncated, "the byte cap is a constant of the measure, not a truncation")
        #expect(outcome.unscoredIDs.isEmpty)
        #expect(outcome.scores["c1"] != nil)
    }

    @Test("cappedText cuts on a scalar boundary") func cappedText() {
        // "target " is 7 bytes; "é" is 2 bytes. A cap of 8 lands inside the
        // scalar and steps back to 7.
        #expect(SubSpanScoring.cappedText("target é", maxBytes: 8) == "target ")
        #expect(SubSpanScoring.cappedText("target é", maxBytes: 9) == "target é")
        #expect(SubSpanScoring.cappedText("target", maxBytes: 100) == "target")
        #expect(SubSpanScoring.cappedText("é", maxBytes: 1) == "")
    }
}

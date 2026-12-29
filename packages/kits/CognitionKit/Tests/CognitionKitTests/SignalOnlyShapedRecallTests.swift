// Signal-only recipe boundary: explicit signal selection never becomes a balanced preset.
// Four behaviours are pinned: a missing signal is returned as unavailable without a balanced
// fallback; an invalid signal mode propagates rather than being treated as an unknown preset;
// balanced and unknown presets keep direct unshaped results; assisted routing falls back to
// the identical balanced source result.
// Every test runs on scripted GeniusLocusKit reads (RecipeEstateReadsFake) and emits no
// telemetry, so none opens an estate or holds the cognition lock.
// Positive stored-vector dispatch is covered by GLK's paired tests on the same
// fixture, GeniusLocusKit/Tests/Fixtures/adr032033/P01-signal-only.json (read below).
// Over 150 lines: one suite's tests; the small-files rule starts a new test file past 300 lines.
import Foundation
import Testing
import GeniusLocusKit
import LocusKit
@testable import CognitionKit
import CognitionKitTestSupport

private struct P01RecipeFixture: Decodable, Sendable {
    struct Source: Decodable, Sendable { let text: String; let wing: String }
    let query: String
    let model_alias: String
    let sources: [Source]
    let invalid_modes: [String]

    static func load() throws -> Self {
        let kitDirectory = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
        let url = kitDirectory.deletingLastPathComponent()
            .appendingPathComponent("GeniusLocusKit/Tests/Fixtures/adr032033/P01-signal-only.json")
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
    }
}

/// Caller-supplied clock for every `ShapedRecall.Input` in this file. A fixed
/// epoch keeps the runs deterministic; the recipe never reads the wall clock.
private let signalOnlyNow = Date(timeIntervalSince1970: 1_700_000_000)

/// Fixed capture instant keeps fixture filing times deterministic.
private let signalOnlyCaptureNow = Date(timeIntervalSince1970: 1_800_000_000)

@Suite("P01 signal-only shaped-recall recipe")
struct SignalOnlyShapedRecallTests {
    @Test("selected missing RI is returned as unavailable without balanced fallback")
    func signalAvailabilitySurvivesRecipe() async throws {
        let fixture = try P01RecipeFixture.load()
        let handle = makeTestHandle()
        let reads = RecipeEstateReadsFake()
        await reads.scriptQuerySignal { _, request in
            guard request.query == fixture.query, request.mode == "only",
                  request.signal == SignalSelector(kind: .dense, model: fixture.model_alias, scope: .estate)
            else { throw FakeUnscripted(verb: "querySignal") }
            return SignalReadResult(items: [], readReceipt: SignalReadReceipt(
                requestedSignal: request.signal, scope: request.signal.scope, availability: "missing"))
        }
        let output = try await ShapedRecall().runReading(
            input: .init(query: fixture.query,
                         signal: .init(kind: .dense, model: fixture.model_alias, scope: .estate),
                         mode: "only", filter: .unconfirmed, limit: 10, now: signalOnlyNow),
            estate: handle, reads: reads)
        let result = try #require(output.selectedSignalResult)
        #expect(result.items.isEmpty)
        #expect(output.matches.isEmpty)
        #expect(output.appliedPreset != "balanced")
        #expect(result.readReceipt.availability == "missing")
        #expect(result.readReceipt.fallback == "none")
        #expect(output.readReceipt == result.readReceipt)
    }

    @Test("invalid signal mode is propagated instead of the unknown-preset fallback")
    func invalidSignalModeDoesNotBecomePreset() async throws {
        let fixture = try P01RecipeFixture.load()
        let handle = makeTestHandle()
        let reads = RecipeEstateReadsFake()
        await reads.scriptQuerySignal { _, request in
            throw SignalReadError.invalidMode(request.mode)
        }
        for mode in fixture.invalid_modes {
            await #expect(throws: (any Error).self) {
                _ = try await ShapedRecall().runReading(
                    input: .init(query: fixture.query,
                                 signal: .init(kind: .dense, model: fixture.model_alias, scope: .estate),
                                 mode: mode, filter: .unconfirmed, limit: 10, now: signalOnlyNow),
                    estate: handle, reads: reads)
            }
        }
    }

    // The fixture's sources as `capture` files them, one second apart, in an
    // estate with no corpus registered. GLK's recall over them is
    // `fakeUnionBestResult` with degraded scoring, answered only for the unshaped
    // full-hydration unionBest/matrixAware request for this query and limit, so
    // a balanced or unknown preset that sent anything else fails here.
    @Test("legacy balanced and unknown preset preserve direct unshaped results")
    func existingPresetBehaviorUnchanged() async throws {
        let fixture = try P01RecipeFixture.load()
        let handle = makeTestHandle()
        let reads = RecipeEstateReadsFake()
        let rows = fixture.sources.enumerated().map { i, source in
            makeTestDrawer(content: source.text, parentNodeId: "p01-recipe-node",
                           filedAt: signalOnlyCaptureNow.addingTimeInterval(Double(i)))
        }
        await reads.scriptRecallRequest { _, request in
            guard request.mode == .unionBest, request.scoring == .matrixAware,
                  request.recallShape == nil, request.frame.hydrationLevel == .full,
                  request.limit == 10, request.queryText == fixture.query
            else { throw FakeUnscripted(verb: "recall(request) \(request)") }
            return fakeUnionBestResult(rows, request, scoring: .degraded)
        }
        await scriptRoomNames(reads, rooms: ["p01-recipe-node": "p01-recipe"], wing: "w")
        let direct = try await reads.recall(handle, GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full,
                               limit: 10, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 10,
            fallback: .allowDegraded, queryText: fixture.query, origin: .internal), now: signalOnlyNow)
        #expect(!direct.hits.isEmpty, "backward compatibility requires a nonempty control")
        for preset in ["balanced", "not-a-known-preset"] {
            let output = try await ShapedRecall().run(
                input: .init(query: fixture.query, preset: preset, filter: .unconfirmed, limit: 10, now: signalOnlyNow),
                estate: handle, reads: reads, kit: GeniusLocusKit())
            #expect(output.appliedPreset == "balanced")
            #expect(output.matches.map(\.id) == direct.hits.map(\.id))
            #expect(output.matches.map(\.score) == direct.hits.map { Double($0.score.final) })
            #expect(output.selectedSignalResult == nil)
            #expect(output.readReceipt == nil)
        }
    }
    @Test("assisted routing explicitly falls back to the identical balanced source result")
    func assistedRoutingFallbackPreservesSources() async throws {
        let fixture = try P01RecipeFixture.load()
        let handle = makeTestHandle()
        let reads = RecipeEstateReadsFake()
        let drawers = fixture.sources.enumerated().map { i, source in
            makeTestDrawer(id: "source-\(i)", content: source.text)
        }
        await reads.scriptRecallRequest { _, request in
            guard request.queryText == fixture.query else { throw FakeUnscripted(verb: "recall query") }
            return makeRecallResult(request: request, hits: fakeHydrated(drawers, request.frame.hydrationLevel).map { makeRecallHit($0) })
        }
        await reads.scriptResolveNodeNames { _, _ in [:] }
        await reads.scriptQuerySignal { _, request in
            SignalReadResult(items: [], readReceipt: SignalReadReceipt(
                requestedSignal: request.signal, scope: request.signal.scope, availability: "missing"))
        }
        let base = try await ShapedRecall().runReading(input: .init(query: fixture.query,
            preset: "balanced", filter: .unconfirmed, limit: 10, now: signalOnlyNow), estate: handle, reads: reads)
        #expect(!base.matches.isEmpty)
        for preset in ShapedRecall.assistedPresetNames.sorted() {
            let scope: SignalScope = preset == "topic_routed" ? .room(UUID().uuidString)
                : preset == "lexicon_expanded" ? .wing(UUID().uuidString) : .estate
            let assisted = try await ShapedRecall().runAssisted(query: fixture.query, preset: preset,
                scope: scope, filter: .unconfirmed, limit: 10, now: signalOnlyNow, estate: handle, reads: reads)
            #expect(assisted.output.matches.map(\.id) == base.matches.map(\.id))
            #expect(assisted.output.matches.map(\.score) == base.matches.map(\.score))
            #expect(assisted.receipt.status == "unavailable")
            #expect(assisted.receipt.fallback == "balanced")
        }
    }

}

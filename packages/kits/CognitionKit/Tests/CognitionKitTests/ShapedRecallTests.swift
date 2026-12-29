// ShapedRecallTests.swift
//
// Recipe shaping on scripted GeniusLocusKit reads (RecipeEstateReadsFake):
// the applied-preset echo and the projection of GLK's hits. The session_hybrid
// preset runs through the recipe's `hybridRecallHook`, set to
// `fakeHybridRecall`, with an unopened kit. No estate is opened and nothing
// here emits telemetry, so no test holds the cognition lock. Catalog
// registration needs no reads.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("ShapedRecallTests")
struct ShapedRecallTests {

    /// Caller-supplied clock for every `ShapedRecall.Input` in this suite. A
    /// fixed epoch keeps the runs deterministic; the recipe never reads the
    /// wall clock.
    private let now = Date(timeIntervalSince1970: 1_700_000_000)

    /// The drawers `capture` files for `contents` into the "ledger" room, one
    /// second apart in input order.
    private func ledger(_ contents: [String]) -> [LocusKit.Drawer] {
        contents.enumerated().map { index, content in
            makeTestDrawer(content: content, parentNodeId: "ledger-node",
                           filedAt: now.addingTimeInterval(Double(index)))
        }
    }

    // CK-SR-1: a known preset echoes the request; survivors carry their bodies.
    @Test("a known preset runs and echoes the applied preset")
    func knownPresetRuns() async throws {
        let handle = makeTestHandle()
        let reads = RecipeEstateReadsFake()
        let drawer = makeTestDrawer(content: "the cat sat on the mat")
        await reads.scriptRecallRequest { _, request in
            guard request.queryText == "cat" else { throw FakeUnscripted(verb: "recall cat") }
            return makeRecallResult(request: request, hits: fakeHydrated([drawer], request.frame.hydrationLevel).map { makeRecallHit($0) })
        }
        await reads.scriptResolveNodeNames { _, _ in [:] }
        let out = try await ShapedRecall().runReading(
            input: .init(query: "cat", preset: "precise",
                         filter: .currentlyBelieve, limit: 10, now: now),
            estate: handle, reads: reads)
        #expect(out.appliedPreset == "precise")
        #expect(!out.matches.isEmpty, "the shaped recall surfaces rows")
        #expect(out.matches.contains { !$0.content.isEmpty },
                ".full hydration carries bodies")
    }

    // CK-SR-4: every roster preset resolves and runs without panic — proves
    // every roster name routes to a recall path. The preset path reads GLK's
    // unionBest hits; session_hybrid reaches hybrid recall over the same rows
    // indexed in BM25 and vectors. The order a shape steers is GLK's own and
    // not this test's point.
    @Test("every roster preset resolves and runs end-to-end")
    func everyPresetRuns() async throws {
        let handle = makeTestHandle()
        let reads = RecipeEstateReadsFake()
        let rows = ledger(["alpha one", "beta two", "gamma three"])
        await reads.scriptRecallRequest { _, request in
            guard request.queryText == "alpha" else { throw FakeUnscripted(verb: "recall alpha") }
            return fakeUnionBestResult(rows, request, scoring: .indexed)
        }
        await scriptRoomNames(reads, rooms: ["ledger-node": "ledger"], wing: "w")
        var recipe = ShapedRecall()
        recipe.hybridRecallHook = fakeHybridRecall(rows, scoring: .indexed)
        let kit = GeniusLocusKit()
        for name in RecallShape.presetNames {
            let out = try await recipe.run(
                input: .init(query: "alpha", preset: name,
                             filter: .currentlyBelieve, limit: 5, now: now),
                estate: handle, reads: reads, kit: kit)
            let expected = RecallShape.presetNames.contains(name) ? name : "balanced"
            #expect(out.appliedPreset == expected,
                    "preset \(name) must run and echo its applied name")
        }
    }

    // CK-SR-5: the recipe is registered in the catalog and discoverable by name.
    @Test("shaped_recall is registered in the catalog")
    func registeredInCatalog() throws {
        let descriptor = try #require(RecipeCatalog.descriptor(named: "shaped_recall"))
        #expect(descriptor.version == "1.0.0")
        #expect(descriptor.requiredCapabilities.isEmpty)
        // The live recipe's metadata matches the catalog descriptor.
        let recipe = ShapedRecall()
        #expect(descriptor.name == recipe.name)
        #expect(descriptor.description == recipe.description)
    }
}

// Gate for the scoped-recall recipe (COGNITIONKIT_SPEC § 4.8, Scoped recall),
// on the recipe read fake.
//
// First fixture: four drawers share the question's words. One carries the
// cue, one is tunnelled to it, one is the source of a fact the cue reaches
// by BM25 (no encoder, so the fact-vector read seeds nothing). The recipe
// must return exactly those three, tagged by how each entered the scope,
// and nothing from outside the neighbourhood however well it matches the
// question. The Rust twin is
// `rust/tests/integration/scoped_recall/cue_neighbourhood.rs`.
//
// The tunnelled-history test: a person's whole tunnelled history, past 512
// children, joins the scope.
//
// The fact-match and no-Corpus fixtures open a live estate and are in the
// CognitionKitIntegrationTests target.

import Testing
import Foundation
import LocusKit
@testable import CognitionKit
@testable import GeniusLocusKit
import CognitionKitTestSupport

/// Fixed index and capture-order anchor; offsets preserve each fixture's filing order.
private let t0 = Date(timeIntervalSince1970: 1_700_000_000)

@Suite("Scoped recall")
struct ScopedRecallTests {
    @Test("the question is searched only inside the cue's neighbourhood")
    func questionSearchedInsideCueNeighbourhood() async throws {
        let handle = makeTestHandle()
        let reads = RecipeEstateReadsFake()
        let hit = makeTestDrawer(id: "hit", content: "Bruno Petrov said the aunt email address is aunt@example.com", filedAt: t0)
        let neighbour = makeTestDrawer(id: "neighbour", content: "the aunt email address changed to aunt.new@example.com", filedAt: t0.addingTimeInterval(1))
        let outsider = makeTestDrawer(id: "outsider", content: "aunt email address aunt email address aunt email address", filedAt: t0.addingTimeInterval(2))
        let factSource = makeTestDrawer(id: "fact-source", content: "her aunt email address is listed as aunt.card@example.com", filedAt: t0.addingTimeInterval(3))
        await reads.scriptFactsNearest { _, _, _ in [] }
        await reads.scriptFactsMatchingText { _, text, _ in
            text == "Bruno Petrov" ? [FactLexicalMatch(factID: "fact", sourceDrawerID: factSource.id, score: 1)] : []
        }
        await reads.scriptMemoriesForFacts { _, _, _ in [:] }
        await reads.scriptActiveTunnels { _, _, _, _ in makeTestTunnels([(hit.id, neighbour.id)], wing: "w") }
        await reads.scriptResolveNodeNames { _, _ in [:] }
        await reads.scriptRecallRequest { _, request in
            if request.queryText == "Bruno Petrov" {
                return makeRecallResult(request: request, hits: fakeHydrated([hit], request.frame.hydrationLevel).map { makeRecallHit($0) })
            }
            if request.queryText == "zzqx nonexistent" {
                return makeRecallResult(request: request, hits: [])
            }
            guard request.queryText == "aunt email address",
                  let scope = request.frame.filterChain.compactMap({ filter -> Set<String>? in
                      if case .idIn(let ids) = filter { return ids }
                      return nil
                  }).first else { throw FakeUnscripted(verb: "scoped search") }
            return makeRecallResult(request: request, hits: fakeHydrated([outsider, hit, neighbour, factSource], request.frame.hydrationLevel)
                .filter { scope.contains($0.id) }.map { makeRecallHit($0) })
        }

        let matches = try await ScopedRecall.run(
            reads: reads, handle: handle, cue: "Bruno Petrov", query: "aunt email address",
            filter: .unconfirmed, wing: "", limit: 10, now: t0)
        let ids = Set(matches.map(\.id))
        #expect(ids == [hit.id, neighbour.id, factSource.id],
                "the scope is the cue hit, its tunnelled neighbour and the source of the cue's fact")
        #expect(!ids.contains(outsider.id), "the best-matching outsider never enters the scope")
        let byID = Dictionary(uniqueKeysWithValues: matches.map { ($0.id, $0) })
        #expect(byID[hit.id]?.source == "hit")
        #expect(byID[neighbour.id]?.source == "tunnel")
        #expect(byID[factSource.id]?.source == "fact")
        #expect(matches.allSatisfy { !$0.content.isEmpty }, "matches carry their bodies")
        let factReads = await reads.calls.filter { $0.hasPrefix("memoriesForFacts:") }
        #expect(!factReads.isEmpty && factReads.allSatisfy { $0.hasSuffix("now: 1700000000.0") },
                "every fact-match read runs at the caller's instant, none clockless")

        // A cue that finds neither a hit nor a fact yields an empty result,
        // not the estate.
        let none = try await ScopedRecall.run(
            reads: reads, handle: handle, cue: "zzqx nonexistent", query: "aunt email address",
            filter: .unconfirmed, wing: "", limit: 10, now: t0)
        #expect(none.isEmpty)
    }

    @Test("a person's whole tunnelled history joins the scope")
    func wholeTunnelledHistoryJoinsTheScope() async throws {
        let handle = makeTestHandle()
        let reads = RecipeEstateReadsFake()
        let profile = makeTestDrawer(id: "profile", content: "Profile of Kanoa Manu, user 00", filedAt: t0)
        let children = (0..<513).map { i in
            makeTestDrawer(id: "child-\(i)", content: i == 512
                ? "we hosted a board game night with friends"
                : "exchange \(i) about the weather and work", filedAt: t0.addingTimeInterval(Double(i + 1)))
        }
        let answer: LocusKit.Drawer? = children[512]
        let outsider = makeTestDrawer(id: "outsider", content: "board game night with friends, board game night")
        let tunnels = children.enumerated().map { i, child in
            Tunnel(id: "tunnel-\(i)", sourceWing: "w", sourceRoom: "r", sourceDrawerId: child.id,
                   targetWing: "w", targetRoom: "r", targetDrawerId: profile.id, label: "parent",
                   kind: .parent, addedBy: "scoped-recall-tests", filedAt: t0.addingTimeInterval(Double(i + 1)))
        }
        await reads.scriptFactsNearest { _, _, _ in [] }
        await reads.scriptFactsMatchingText { _, _, _ in [] }
        await reads.scriptMemoriesForFacts { _, _, _ in [:] }
        await reads.scriptActiveTunnels { _, _, _, _ in tunnels }
        await reads.scriptResolveNodeNames { _, _ in [:] }
        await reads.scriptRecallRequest { _, request in
            if request.queryText == "Kanoa Manu" {
                return makeRecallResult(request: request, hits: fakeHydrated([profile], request.frame.hydrationLevel).map { makeRecallHit($0) })
            }
            guard request.queryText == "board game night with friends",
                  let scope = request.frame.filterChain.compactMap({ filter -> Set<String>? in
                      if case .idIn(let ids) = filter { return ids }
                      return nil
                  }).first else { throw FakeUnscripted(verb: "scoped search") }
            let hits = fakeHydrated([children[512], outsider], request.frame.hydrationLevel)
                .filter { scope.contains($0.id) }.map { makeRecallHit($0) }
            return makeRecallResult(request: request, hits: hits)
        }

        let matches = try await ScopedRecall.run(
            reads: reads, handle: handle, cue: "Kanoa Manu", query: "board game night with friends",
            filter: .unconfirmed, wing: "", limit: 10, now: t0)
        let ids = matches.map(\.id)
        #expect(ids.first == answer?.id, "the person's own exchange is found inside their whole history")
        #expect(!ids.contains(outsider.id), "another person's history never enters the scope")
    }
}

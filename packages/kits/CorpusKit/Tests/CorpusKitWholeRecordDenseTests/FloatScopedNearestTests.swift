import CorpusKitTestSupport
import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
@testable import CorpusKit
@testable import CorpusKitWholeRecordDense
import CorpusKitProviders
import SynapseKit
import EngramLib

@Suite("CorpusContentEngine scoped dense reads (scope before top-k)", .serialized, .scratchDirectory)
struct FloatScopedNearestTests {

    /// The scoped nearest lane ranks only the scope's rows: every hit is in
    /// scope and the list is the scope's brute-force top-k, ids and values.
    /// The id order is the cross-port conformance vector.
    @Test func scopedNearestIsTheScopesTrueTopK() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let engine = try await makeThirtyDocEngine()
            let vectors = await engine.embedQueryPerSignal("text 7 of thirty")
            let scoped = await engine.floatNearestPerSignalWithDiscrimination(
                query: "text 7 of thirty", queryVectors: vectors, limit: 4, metric: .cosine, within: Self.scopedTestScope)
            let truth = await bruteForceScoped(engine, query: "text 7 of thirty", scope: Self.scopedTestScope,
                                               limit: 4, nearest: true)
            #expect(scoped.map(\.modelID) == ["test-spread-a", "test-spread-b"])
            for entry in scoped {
                guard case .hits(let hits) = entry.outcome else {
                    Issue.record("\(entry.modelID): expected hits, got \(entry.outcome)")
                    continue
                }
                #expect(hits.allSatisfy { Self.scopedTestScope.contains($0.itemID) }, "\(entry.modelID): every hit is in scope")
                #expect(hits.map(\.itemID) == truth[entry.modelID]?.map(\.itemID), "\(entry.modelID): the scope's top-k")
                #expect(hits.map(\.similarity) == truth[entry.modelID]?.map(\.similarity), "\(entry.modelID): the back-fill values")
                #expect(entry.discrimination != nil, "\(entry.modelID): a hit list carries its discrimination signal")
            }
            let idsBySignal = Dictionary(uniqueKeysWithValues: scoped.map { entry -> (String, [String]) in
                if case .hits(let hits) = entry.outcome { return (entry.modelID, hits.map(\.itemID)) }
                return (entry.modelID, [])
            })
            #expect(idsBySignal["test-spread-a"] == Self.scopedConformanceVector)
            #expect(idsBySignal["test-spread-b"] == Self.scopedConformanceVector)
        }
    }

    /// The unscoped estate-wide head holds none of the scope's rows here, so
    /// the global top-k filtered to the scope is empty while the scoped read
    /// fills its k: the defect the scope-first read removes.
    @Test func theEstateHeadStarvesTheScope() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let engine = try await makeThirtyDocEngine()
            let vectors = await engine.embedQueryPerSignal("text 7 of thirty")
            let global = await engine.floatNearestPerSignalWithDiscrimination(
                query: "text 7 of thirty", queryVectors: vectors, limit: 4)
            let scoped = await engine.floatNearestPerSignalWithDiscrimination(
                query: "text 7 of thirty", queryVectors: vectors, limit: 4, metric: .cosine, within: Self.scopedTestScope)
            for (g, s) in zip(global, scoped) {
                guard case .hits(let gh) = g.outcome, case .hits(let sh) = s.outcome else {
                    Issue.record("\(g.modelID): expected hits from both reads"); continue
                }
                #expect(gh.filter { Self.scopedTestScope.contains($0.itemID) }.count < 4,
                        "\(g.modelID): the estate-wide head does not hold the scope's k")
                #expect(sh.count == 4, "\(s.modelID): the scoped read fills its k")
            }
        }
    }

    /// A scope that holds every row returns the unscoped list: the same ids
    /// in the same order, and values within one quantisation step (1e-4).
    /// The scoped read scores with the back-fill kernel and the unscoped read
    /// with the resident index's; the two round apart in the last place, so exact
    /// value equality is not the contract.
    @Test func aScopeOfEveryRowEqualsTheUnscopedRead() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let engine = try await FloatSimilarityEmbeddedTests.makeTwoSignalEngine()
            let all = Set((0..<5).map { "doc\($0)" })
            let vectors = await engine.embedQueryPerSignal("text 12 of thirty")
            let global = await engine.floatNearestPerSignalWithDiscrimination(
                query: "text 12 of thirty", queryVectors: vectors, limit: 5)
            let scoped = await engine.floatNearestPerSignalWithDiscrimination(
                query: "text 12 of thirty", queryVectors: vectors, limit: 5, metric: .cosine, within: all)
            for (g, s) in zip(global, scoped) {
                guard case .hits(let gh) = g.outcome, case .hits(let sh) = s.outcome else {
                    Issue.record("\(g.modelID): expected hits from both reads"); continue
                }
                #expect(gh.map(\.itemID) == sh.map(\.itemID), "\(g.modelID): same ids in the same order")
                #expect(zip(gh, sh).allSatisfy { abs($0.similarity - $1.similarity) <= 1.0e-4 + Float.ulpOfOne },
                        "\(g.modelID): values within one quantisation step")
                #expect((g.discrimination == nil) == (s.discrimination == nil))
            }
        }
    }

    /// An empty scope ranks nothing and is not dark; a scope whose ids hold
    /// no stored row reports no float rows, as an estate with none does.
    @Test func emptyAndRowlessScopes() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            // Neither scope names an indexed row; the smaller two-signal fixture suffices.
            let engine = try await FloatSimilarityEmbeddedTests.makeTwoSignalEngine()
            let vectors = await engine.embedQueryPerSignal("text 3 of thirty")
            let empty = await engine.floatNearestPerSignalWithDiscrimination(
                query: "text 3 of thirty", queryVectors: vectors, limit: 4, metric: .cosine, within: [])
            for entry in empty {
                guard case .hits(let hits) = entry.outcome, hits.isEmpty else {
                    Issue.record("\(entry.modelID): an empty scope returns an empty hit list, got \(entry.outcome)"); continue
                }
                #expect(entry.discrimination == nil)
            }
            let rowless = await engine.floatNearestPerSignalWithDiscrimination(
                query: "text 3 of thirty", queryVectors: vectors, limit: 4, metric: .cosine, within: ["never-indexed"])
            for entry in rowless {
                guard case .unavailableNoFloatRows = entry.outcome else {
                    Issue.record("\(entry.modelID): a rowless scope reports no float rows, got \(entry.outcome)"); continue
                }
            }
        }
    }

    /// The scoped farthest lane is the scope's brute-force bottom-k.
    @Test func scopedFarthestIsTheScopesBottomK() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let engine = try await makeThirtyDocEngine()
            let scoped = await engine.floatFarthestPerSignal(
                query: "text 7 of thirty", limit: 3, metric: .cosine, within: Self.scopedTestScope)
            let truth = await bruteForceScoped(engine, query: "text 7 of thirty", scope: Self.scopedTestScope,
                                               limit: 3, nearest: false)
            for entry in scoped {
                guard case .hits(let hits) = entry.outcome else {
                    Issue.record("\(entry.modelID): expected hits, got \(entry.outcome)"); continue
                }
                #expect(hits.map(\.itemID) == truth[entry.modelID]?.map(\.itemID))
                #expect(hits.map(\.similarity) == truth[entry.modelID]?.map(\.similarity))
            }
        }
    }
}

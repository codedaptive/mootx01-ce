import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SQLite3
import Testing
@testable import CorpusKitTestSupport
@testable import CorpusKit

@Suite(.serialized, .scratchDirectory)
struct BM25AsideCatchUpIntegrationTests {
    actor BuildWrites {
        private var task: Task<Void, Error>?

        func start(_ store: InvertedIndexStore) async {
            guard task == nil else { return }
            await withCheckedContinuation { continuation in
                task = Task {
                    continuation.resume()
                    try await store.index(itemID: "during", tokens: ["buildonly", "common"])
                    try await store.index(itemID: "a", tokens: ["target", "target", "blue"])
                    try await store.remove(itemID: "b")
                }
            }
        }

        func finish() async throws {
            let task = try #require(task)
            try await task.value
        }
    }

    @Test(.timeLimit(.minutes(1))) func writesDuringTheBuildAreReplayedAndRankLikeAFreshBuild() async throws {
        let (storage, store, _) = try await BM25OverlayIntegrationTests().estate()
        defer { Task { await storage.close() } }
        let writes = BuildWrites()
        let outcome = try await store.buildAside {
            await writes.start(store)
            return true
        }
        try await writes.finish()
        guard case let .built(index, token) = outcome else {
            Issue.record("aside build did not complete")
            return
        }
        for n in 0..<100 {
            try await store.index(itemID: "bulk-\(n)", tokens: ["bulk", "common"])
        }
        #expect(await store.catchUpAndPublish(index, token: token))
        let fresh = try await BM25ResidentIndex(
            termFreqs: store.loadTermFreqsTransient(), docLengths: store.loadDocLengthsTransient())
        for terms in [["common"], ["target", "blue"], ["bulk"], ["oldonly"], ["buildonly"]] {
            for k in [5, 200] {
                #expect(try await store.topK(queryTerms: terms, k: k) == fresh.topK(queryTerms: terms, k: k))
            }
        }
        #expect(try await store.topK(queryTerms: ["buildonly"], k: 10).map(\.itemID) == ["during"])
    }

    @Test(.timeLimit(.minutes(1))) func queriesAnswerDuringTheBuildWithoutWaiting() async throws {
        let (storage, store, _) = try await BM25OverlayIntegrationTests().estate()
        defer { Task { await storage.close() } }
        let (answers, continuation) = AsyncStream<[String]>.makeStream()
        let outcome = try await store.buildAside {
            do {
                continuation.yield(try await store.topK(queryTerms: ["common"], k: 10).map(\.itemID))
                return true
            } catch {
                Issue.record("query during build failed: \(error)")
                return false
            }
        }
        continuation.finish()
        var pageCount = 0
        for await answer in answers {
            pageCount += 1
            #expect(answer == ["c", "a", "b", "f"])
        }
        #expect(pageCount > 0)
        guard case let .built(index, token) = outcome else {
            Issue.record("aside build did not complete")
            return
        }
        #expect(await store.catchUpAndPublish(index, token: token))
    }

    @Test(.timeLimit(.minutes(1))) func giveWayDiscardsTheAside() async throws {
        let (storage, store, _) = try await BM25OverlayIntegrationTests().estate()
        defer { Task { await storage.close() } }
        let outcome = try await store.buildAside { false }
        guard case .gaveWay = outcome else {
            Issue.record("aside build did not give way")
            return
        }
        #expect(try await store.topK(queryTerms: ["common"], k: 10).map(\.itemID) == ["c", "a", "b", "f"])
        try await store.index(itemID: "after", tokens: ["afterterm"])
        let next = try await store.buildAside { true }
        guard case let .built(index, token) = next else {
            Issue.record("second aside build did not complete")
            return
        }
        #expect(await store.catchUpAndPublish(index, token: token))
        #expect(try await store.topK(queryTerms: ["afterterm"], k: 10).map(\.itemID) == ["after"])
    }
}

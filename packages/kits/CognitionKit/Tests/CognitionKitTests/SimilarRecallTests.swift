import Testing
import Foundation
import GeniusLocusKit
import LocusKit
@testable import CognitionKit
import CognitionKitTestSupport

@Suite("SimilarRecall")
struct SimilarRecallTests {
    // Twin of Rust `no_registered_corpus_returns_no_matches` (similar_recall/tests.rs).
    // The script answers as GLK `similarRecall` does with no corpus engine
    // registered: no hits. The recipe returns no matches, reads the lane once,
    // and asks for no room names, since no hit names a parent node.
    @Test("similar recall with no registered corpus returns no matches")
    func noRegisteredCorpusReturnsNoMatches() async throws {
        let reads = RecipeEstateReadsFake()
        await reads.scriptSimilarRecall { _, _, _, _ in [] }

        let output = try await SimilarRecall().run(
            input: .init(query: "how long before the api gives up?", limit: 5, filter: .currentlyBelieve),
            estate: makeTestHandle(), reads: reads)
        #expect(output.matches.isEmpty)
        let calls = await reads.calls
        #expect(calls.count == 1)
        #expect(calls.first?.hasPrefix("similarRecall:") == true)
    }
}

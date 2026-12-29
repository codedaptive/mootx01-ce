// §4 of the discrimination-signal tests: the single-hit outcome.
// The sections and model helpers are described in DiscriminationSignalTests.swift.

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

// MARK: - §4: Single-hit outcome

@Suite("§4 FloatDiscriminationSignal — single-hit outcome", .serialized, .scratchDirectory)
struct DiscriminationSignalSingleHit {

    // When only one hit, max == min → spread = 0.0.
    @Test("single hit → relativeSpread = 0.0") func singleHit() throws {
        let hits: [(itemID: String, similarity: Float)] = [(itemID: "only", similarity: 0.75)]
        let sig = try #require(Corpus.discriminationSignal(from: .hits(hits)))
        #expect(sig.relativeSpread == 0.0,
            "single hit: max == min, spread must be 0.0; got \(sig.relativeSpread)")
        #expect(sig.hitCount == 1)
    }
}

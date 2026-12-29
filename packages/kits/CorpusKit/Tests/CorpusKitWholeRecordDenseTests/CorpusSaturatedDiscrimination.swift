// §8 of the discrimination-signal tests: the saturated fixture on Corpus.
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

// MARK: - §8: Corpus integration — saturated fixture

@Suite("§8 Corpus — saturated discrimination signal", .serialized, .scratchDirectory)
struct CorpusSaturatedDiscrimination {

    /// uniformModel() → all texts return the same direction vector → cosine always 1.0.
    @Test("saturated fixture: floatNearestPerSignalWithDiscrimination returns spread < 0.10")
    func saturatedFixture() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let storage = try makeScratchStorage()
            let corpus = try await Corpus(storage: storage, model: uniformModel())

            try await corpus.ingest("document one text",   sourceID: "d1", now: testNow)
            try await corpus.ingest("document two text",   sourceID: "d2", now: testNow)
            try await corpus.ingest("document three text", sourceID: "d3", now: testNow)

            let results = await corpus.floatNearestPerSignalWithDiscrimination(
                query: "any query here", limit: 3)
            let first = try #require(results.first)
            guard case .hits = first.outcome else {
                Issue.record("expected .hits outcome; got \(first.outcome)")
                return
            }
            let disc = try #require(first.discrimination,
                "saturated fixture must produce a non-nil discrimination signal")
            #expect(disc.relativeSpread < 0.10,
                "saturated fixture must produce spread < 0.10; got \(disc.relativeSpread)")
        }
    }
}

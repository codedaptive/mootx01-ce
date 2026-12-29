// §6 of the discrimination-signal tests: the saturated fixture on CorpusContentEngine.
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

// MARK: - §6: CorpusContentEngine integration — saturated fixture

@Suite("§6 CorpusContentEngine — saturated discrimination signal", .serialized, .scratchDirectory)
struct ContentEngineSaturatedDiscrimination {

    /// uniformModel() returns the same 384-d direction for every text.
    /// All (query, doc) pairs have cosine 1.0 → relative spread = 0.0.
    @Test("saturated fixture: floatNearestPerSignalWithDiscrimination returns spread < 0.10")
    func saturatedFixture() async throws {
        try await GlobalTestLock.shared.withSharedLock {
            let (engine, store) = try await makeEngine(model: uniformModel())

            _ = try await store.put("document one text",   id: "d1", now: testNow)
            _ = try await store.put("document two text",   id: "d2", now: testNow)
            _ = try await store.put("document three text", id: "d3", now: testNow)
            _ = try await store.put("document four text",  id: "d4", now: testNow)
            try await engine.indexContent(id: "d1", now: testNow)
            try await engine.indexContent(id: "d2", now: testNow)
            try await engine.indexContent(id: "d3", now: testNow)
            try await engine.indexContent(id: "d4", now: testNow)

            let results = await engine.floatNearestPerSignalWithDiscrimination(
                query: "any query text", limit: 4)
            let first = try #require(results.first)
            guard case .hits = first.outcome else {
                Issue.record("expected .hits outcome; got \(first.outcome)")
                return
            }
            let disc = try #require(first.discrimination,
                "saturated fixture must produce a non-nil discrimination signal")
            // All cosines = 1.0 (same uniform direction) → spread = (1.0 - 1.0) / 1.0 = 0.0
            #expect(disc.relativeSpread < 0.10,
                "saturated fixture must produce spread < 0.10; got \(disc.relativeSpread)")
        }
    }
}

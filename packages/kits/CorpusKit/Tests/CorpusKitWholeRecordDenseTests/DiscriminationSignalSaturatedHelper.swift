// §2 of the discrimination-signal tests: the saturated fixture via the static helper (synthetic hits).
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

// MARK: - §2: Saturated fixture via static helper (synthetic hits)

@Suite("§2 FloatDiscriminationSignal — saturated fixture (synthetic hits)", .serialized, .scratchDirectory)
struct DiscriminationSignalSaturatedHelper {

    // §2a — typical saturated regime: top-K cosines in [0.93, 0.98]
    // relativeSpread = (0.98 − 0.93) / 0.98 ≈ 0.051 — well below 0.15.
    @Test("uniform high cosines → relativeSpread < 0.10") func saturatedTypical() throws {
        let hits: [(itemID: String, similarity: Float)] = [
            (itemID: "a", similarity: 0.98),
            (itemID: "b", similarity: 0.96),
            (itemID: "c", similarity: 0.95),
            (itemID: "d", similarity: 0.94),
            (itemID: "e", similarity: 0.93),
        ]
        let sig = try #require(Corpus.discriminationSignal(from: .hits(hits)),
            "saturated .hits must produce a non-nil discrimination signal")
        // relativeSpread = (0.98 - 0.93) / 0.98 ≈ 0.051
        #expect(sig.relativeSpread < 0.10,
            "saturated regime must produce spread < 0.10; got \(sig.relativeSpread)")
        #expect(sig.hitCount == 5)
    }

    // §2b — uniform identical cosines → spread = 0.0
    @Test("uniform identical cosines → relativeSpread = 0.0") func saturatedUniform() throws {
        let hits: [(itemID: String, similarity: Float)] = [
            (itemID: "a", similarity: 0.95),
            (itemID: "b", similarity: 0.95),
            (itemID: "c", similarity: 0.95),
        ]
        let sig = try #require(Corpus.discriminationSignal(from: .hits(hits)))
        #expect(sig.relativeSpread == 0.0,
            "uniform cosines must yield spread = 0.0; got \(sig.relativeSpread)")
    }

    // §2c — non-positive max cosine → spread = 0.0 (safe fallback)
    @Test("non-positive max cosine → relativeSpread = 0.0") func nonPositiveMaxCosine() throws {
        let hits: [(itemID: String, similarity: Float)] = [
            (itemID: "a", similarity: -0.10),
            (itemID: "b", similarity: -0.50),
        ]
        let sig = try #require(Corpus.discriminationSignal(from: .hits(hits)))
        #expect(sig.relativeSpread == 0.0,
            "non-positive max cosine must yield spread = 0.0; got \(sig.relativeSpread)")
    }
}

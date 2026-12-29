// §3 of the discrimination-signal tests: the contrastive fixture via the static helper (synthetic hits).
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

// MARK: - §3: Contrastive fixture via static helper (synthetic hits)

@Suite("§3 FloatDiscriminationSignal — contrastive fixture (synthetic hits)", .serialized, .scratchDirectory)
struct DiscriminationSignalContrastiveHelper {

    // §3a — typical contrastive regime: clear winner at 0.85, field in [0.40, 0.55]
    // relativeSpread = (0.85 − 0.40) / 0.85 ≈ 0.529 — well above 0.15.
    @Test("clear winner → relativeSpread ≥ 0.15") func contrastiveTypical() throws {
        let hits: [(itemID: String, similarity: Float)] = [
            (itemID: "winner", similarity: 0.85),
            (itemID: "b",      similarity: 0.55),
            (itemID: "c",      similarity: 0.48),
            (itemID: "d",      similarity: 0.40),
        ]
        let sig = try #require(Corpus.discriminationSignal(from: .hits(hits)),
            "contrastive .hits must produce a non-nil discrimination signal")
        // relativeSpread = (0.85 - 0.40) / 0.85 ≈ 0.529
        #expect(sig.relativeSpread >= 0.15,
            "contrastive regime must produce spread ≥ 0.15; got \(sig.relativeSpread)")
        #expect(sig.hitCount == 4)
    }

    // §3b — maximum spread: max = 1.0, min = 0.0 → spread = 1.0
    @Test("orthogonal cosines → relativeSpread = 1.0") func orthogonalCosines() throws {
        let hits: [(itemID: String, similarity: Float)] = [
            (itemID: "match", similarity: 1.0),
            (itemID: "miss",  similarity: 0.0),
        ]
        let sig = try #require(Corpus.discriminationSignal(from: .hits(hits)))
        #expect(abs(sig.relativeSpread - 1.0) < 0.001,
            "orthogonal pair must yield spread ≈ 1.0; got \(sig.relativeSpread)")
    }
}

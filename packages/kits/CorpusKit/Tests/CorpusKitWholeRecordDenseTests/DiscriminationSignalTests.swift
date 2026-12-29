// DiscriminationSignalTests.swift (§1; the shared description of §1-§8)
//
// Tests for FloatDiscriminationSignal and floatNearestPerSignalWithDiscrimination.
// Saturation-aware discrimination signal, CorpusKit measurement half.
//
// Coverage:
//   §1  Corpus.discriminationSignal(from:) — nil for every non-.hits outcome.
//   §2  saturated fixture via helper: uniform high cosines → relativeSpread < 0.10.
//   §3  contrastive fixture via helper: clear winner → relativeSpread ≥ 0.15.
//   §4  single-hit: spread = 0.0 (max == min when |K| = 1).
//   §5  contrastive fixture via CorpusContentEngine integration.
//   §6  saturated fixture via CorpusContentEngine integration.
//   §7  contrastive fixture via Corpus integration.
//   §8  saturated fixture via Corpus integration.
//
// This file holds §1. §2-§4 are in DiscriminationSignalSaturatedHelper.swift,
// DiscriminationSignalContrastiveHelper.swift and DiscriminationSignalSingleHit.swift;
// §5-§8 are in DiscriminationSignalEngineTests.swift, ContentEngineSaturatedDiscrimination.swift,
// CorpusContrastiveDiscrimination.swift and CorpusSaturatedDiscrimination.swift.
// §5/§6 exercise CorpusContentEngine.floatNearestPerSignalWithDiscrimination.
// §7/§8 exercise Corpus.floatNearestPerSignalWithDiscrimination.
//
// Model helpers:
//   directionalModel() — one-hot 384-d by FNV-1a hash of UTF-8 bytes; orthogonal for distinct texts.
//   uniformModel()     — all texts return the same direction; cosine always 1.0.
//
// INTELLECTUS LOCK: all tests that call corpus.ingest or engine.indexContent
// hold GlobalTestLock.shared to prevent telemetry cross-contamination.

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

// MARK: - §1: Corpus.discriminationSignal(from:) — nil for all dark outcomes

@Suite("§1 FloatDiscriminationSignal — nil for dark outcomes", .serialized, .scratchDirectory)
struct DiscriminationSignalNilForDarkOutcomes {

    @Test("nil for .emptyQuery") func nilForEmptyQuery() {
        #expect(Corpus.discriminationSignal(from: .emptyQuery) == nil)
    }

    @Test("nil for .unavailableProviderOptOut") func nilForProviderOptOut() {
        #expect(Corpus.discriminationSignal(from: .unavailableProviderOptOut) == nil)
    }

    @Test("nil for .unavailableNoVocabHit") func nilForNoVocabHit() {
        #expect(Corpus.discriminationSignal(from: .unavailableNoVocabHit) == nil)
    }

    @Test("nil for .unavailableNoFloatRows") func nilForNoFloatRows() {
        #expect(Corpus.discriminationSignal(from: .unavailableNoFloatRows) == nil)
    }

    @Test("nil for .storeError") func nilForStoreError() {
        let err = NSError(domain: "test", code: 1)
        #expect(Corpus.discriminationSignal(from: .storeError(err)) == nil)
    }

    @Test("nil for empty .hits list") func nilForEmptyHits() {
        // An empty hits list is treated as a dark outcome for discrimination purposes.
        let empty: [(itemID: String, similarity: Float)] = []
        #expect(Corpus.discriminationSignal(from: .hits(empty)) == nil)
    }
}

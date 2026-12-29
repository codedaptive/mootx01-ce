// DualTextIndexingTests.swift
//
// Tests for the CorpusKit dual-text indexing capability. This file holds only the
// CorpusContentRecord field tests; items 1 and 3-5 below are in
// CorpusContentEngineDualTextSourceProtocolTests.swift, item 2 in
// CorpusDocumentStoreDualTextTests.swift, and the standalone ingest cases (items 2
// and 4) in CorpusContentEngineIngestDualTextTests.swift.
//
// Coverage:
//   1. Source-protocol mode (external content, as MOOTx01 uses) — dense text
//      used when the source adapter supplies it in CorpusContentRecord.
//   2. Internal text-storage mode (CorpusDocumentStore, standalone SDK use) —
//      dense text stored/retrieved via corpus_documents.dense_text column.
//   3. Dense text used for embedding, lexical text used for BM25 (isolation).
//   4. Retrain/reindex recomposition: trainTrainableSlots and reindex both
//      use effectiveDenseText, not lexical text.
//   5. nil denseCompositionText ↔ zero behavior change for existing consumers.
//

import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - CorpusContentRecord unit tests

@Suite("CorpusContentRecord dual-text fields", .scratchDirectory)
struct CorpusContentRecordDualTextTests {

    @Test("effectiveDenseText returns text when denseCompositionText is nil")
    func effectiveDenseTextFallsBackToText() {
        let record = CorpusContentRecord(
            id: "r1", revision: 1,
            digest: CorpusContentDigest.digest("hello"),
            text: "hello", filedAt: Date(timeIntervalSince1970: 1_000))
        #expect(record.denseCompositionText == nil)
        #expect(record.effectiveDenseText == "hello")
    }

    @Test("effectiveDenseText returns denseCompositionText when set")
    func effectiveDenseTextReturnsDenseWhenSet() {
        let record = CorpusContentRecord(
            id: "r1", revision: 1,
            digest: CorpusContentDigest.digest("hello world"),
            text: "hello world",
            filedAt: Date(timeIntervalSince1970: 1_000),
            denseCompositionText: "hello")
        #expect(record.denseCompositionText == "hello")
        #expect(record.effectiveDenseText == "hello")
    }

    @Test("Equatable considers denseCompositionText")
    func equatableConsidersDenseText() {
        let a = CorpusContentRecord(
            id: "r1", revision: 1,
            digest: CorpusContentDigest.digest("text"),
            text: "text", filedAt: Date(timeIntervalSince1970: 1_000), denseCompositionText: "dense")
        let b = CorpusContentRecord(
            id: "r1", revision: 1,
            digest: CorpusContentDigest.digest("text"),
            text: "text", filedAt: Date(timeIntervalSince1970: 1_000), denseCompositionText: nil)
        let c = CorpusContentRecord(
            id: "r1", revision: 1,
            digest: CorpusContentDigest.digest("text"),
            text: "text", filedAt: Date(timeIntervalSince1970: 1_000), denseCompositionText: "dense")
        #expect(a != b)
        #expect(a == c)
    }
}

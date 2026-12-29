// SSCFactsBM25Tests.swift
//
// The facts stored in `ssc_facts` reach BM25 through the lexical supplement.

import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

/// Minimal in-memory source for BM25 supplement smoke tests.
private actor SSCTestSource: CorpusContentSource {
    private var records: [CorpusContentID: CorpusContentRecord] = [:]
    private var changeSeq = 0
    private var changeLog: [(CorpusContentChange, Int)] = []

    func put(id: CorpusContentID, text: String, sscFacts: String?) {
        let digest = CorpusContentDigest.digest(text)
        records[id] = CorpusContentRecord(
            id: id, revision: 1, digest: digest,
            text: text, filedAt: Date(timeIntervalSince1970: 1_000), sscFacts: sscFacts)
        changeSeq += 1
        changeLog.append((.upsert(id: id, revision: 1, digest: digest), changeSeq))
    }

    func record(for id: CorpusContentID) async throws -> CorpusContentRecord? {
        records[id]
    }

    func changes(
        since cursor: String?, limit: Int
    ) async throws -> CorpusContentChangeBatch {
        let after = cursor.flatMap(Int.init) ?? 0
        let page = changeLog.filter { $0.1 > after }.prefix(limit)
        guard !page.isEmpty else { return .empty }
        return CorpusContentChangeBatch(
            changes: page.map(\.0), nextCursor: String(page.last!.1))
    }

    func activeContentIDs() async throws -> [CorpusContentID] {
        records.keys.sorted()
    }
}

@Suite("SSC facts reach BM25", .scratchDirectory)
struct SSCFactsBM25Tests {

    private func makeEngine(
        source: any CorpusContentSource
    ) async throws -> CorpusContentEngine {
        let storage = try makeScratchStorage()
        let config = try CorpusContentConfiguration(mode: .standalone, indexUnit: .wholeContent)
        try await migrateStandaloneProfile(storage)
        return try await CorpusContentEngine(
            storage: storage, configuration: config, source: source,
            models: [.default])
    }

    @Test("a term in ssc_facts but not in content is keyword-recallable")
    func sscFactsTermRecallable() async throws {
        // Failure mode: supplement is not appended → "brazil" is not indexed.
        let source = SSCTestSource()
        // Content has no mention of "brazil"; ssc_facts supplies it.
        await source.put(id: "doc1",
                         text: "We visited a wonderful city last summer.",
                         sscFacts: "place: brazil")
        await source.put(id: "doc2",
                         text: "The robotics project deadline moved again.",
                         sscFacts: nil)

        let engine = try await makeEngine(source: source)
        let now = Date(timeIntervalSince1970: 1_000)
        try await engine.indexContent(id: "doc1", now: now)
        try await engine.indexContent(id: "doc2", now: now)

        #expect(try await engine.bm25TopK(query: "brazil", limit: 5).map(\.id) == ["doc1"],
                "ssc_facts term must be keyword-recallable via the supplement")
        #expect(try await engine.bm25TopK(query: "robotics", limit: 5).map(\.id) == ["doc2"])
    }

    @Test("old content with (*[ … ]*) block is indexed once, not twice")
    func oldContentNotDoubleIndexed() async throws {
        // Delimiters are verbatim data; only the dedicated facts field adds a supplement.
        let oldContent = "I enjoy painting. (*[ kind: hobby, entity: painting ]*)"
        let facts = "kind: hobby, entity: painting"
        let source = SSCTestSource()
        await source.put(id: "doc1", text: oldContent, sscFacts: facts)
        let composedSource = SSCTestSource()
        await composedSource.put(id: "doc1", text: oldContent + " " + facts, sscFacts: nil)
        let controlSource = SSCTestSource()
        await controlSource.put(id: "doc1", text: oldContent, sscFacts: nil)

        let engine = try await makeEngine(source: source)
        let composedEngine = try await makeEngine(source: composedSource)
        let controlEngine = try await makeEngine(source: controlSource)
        let now = Date(timeIntervalSince1970: 1_000)
        for candidate in [engine, composedEngine, controlEngine] {
            try await candidate.indexContent(id: "doc1", now: now)
        }

        let results = try await engine.bm25TopK(query: "hobby painting", limit: 5)
        let composedResults = try await composedEngine.bm25TopK(query: "hobby painting", limit: 5)
        let controlResults = try await controlEngine.bm25TopK(query: "hobby painting", limit: 5)
        #expect(results.map(\.id) == ["doc1"])
        #expect(results.map(\.id) == composedResults.map(\.id))
        #expect(results.map { $0.score.bitPattern } == composedResults.map { $0.score.bitPattern })
        #expect(controlResults.map(\.id) == ["doc1"])
        #expect(results.map { $0.score.bitPattern } != controlResults.map { $0.score.bitPattern })
    }
}

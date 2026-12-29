import Foundation
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

// MARK: - CorpusDocumentStore dual-text tests (internal text-storage mode)
@Suite("CorpusDocumentStore dual-text (standalone mode)", .scratchDirectory)
struct CorpusDocumentStoreDualTextTests {
    @Test("put with nil denseCompositionText stores NULL and returns nil")
    func putWithNilDenseTextRoundTrips() async throws {
        let store = try await makeStore()
        let record = try await store.put("hello world", id: "doc1", now: Date())
        #expect(record.denseCompositionText == nil)
        let fetched = try await store.record(for: "doc1")
        #expect(fetched?.denseCompositionText == nil)
        #expect(fetched?.effectiveDenseText == "hello world")
    }

    @Test("put with denseCompositionText stores and retrieves it")
    func putWithDenseTextRoundTrips() async throws {
        let store = try await makeStore()
        let record = try await store.put(
            "hello world stopwords everywhere",
            denseCompositionText: "hello world",
            id: "doc1", now: Date())
        #expect(record.denseCompositionText == "hello world")
        #expect(record.text == "hello world stopwords everywhere")
        let fetched = try await store.record(for: "doc1")
        #expect(fetched?.denseCompositionText == "hello world")
        #expect(fetched?.effectiveDenseText == "hello world")
        #expect(fetched?.text == "hello world stopwords everywhere")
    }

    @Test("put idempotent: unchanged text AND unchanged denseCompositionText returns same record")
    func putIdempotentOnBothTextsUnchanged() async throws {
        let store = try await makeStore()
        let first = try await store.put(
            "lexical text", denseCompositionText: "dense text",
            id: "doc1", now: Date())
        let second = try await store.put(
            "lexical text", denseCompositionText: "dense text",
            id: "doc1", now: Date())
        #expect(first == second)
    }

    @Test("changing only denseCompositionText bumps revision")
    func changingOnlyDenseTextBumpsRevision() async throws {
        let store = try await makeStore()
        let first = try await store.put(
            "lexical text", denseCompositionText: "dense v1",
            id: "doc1", now: Date())
        #expect(first.revision == 1)
        let second = try await store.put(
            "lexical text", denseCompositionText: "dense v2",
            id: "doc1", now: Date())
        // Dense text changed → revision bumps even though lexical text is same.
        #expect(second.revision == 2)
        #expect(second.denseCompositionText == "dense v2")
    }

    @Test("batch records(for:) returns denseCompositionText for all IDs")
    func batchRecordsReturnsDenseText() async throws {
        let store = try await makeStore()
        _ = try await store.put("a text", denseCompositionText: "a dense", id: "a", now: Date())
        _ = try await store.put("b text", denseCompositionText: nil, id: "b", now: Date())
        let fetched = try await store.records(for: ["a", "b"])
        #expect(fetched["a"]?.denseCompositionText == "a dense")
        #expect(fetched["b"]?.denseCompositionText == nil)
    }
}

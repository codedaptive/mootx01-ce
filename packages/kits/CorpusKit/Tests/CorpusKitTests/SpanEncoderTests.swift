// The span encoder over a fake inference closure.
//
// Failure modes: a prefix that is not applied (the closure would see the
// bare text's ids), a vector returned without L2 normalisation, and a batch
// boundary that drops or reorders spans.

import Testing
import Foundation
import SynapseKit
@testable import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

/// Records every token-id array the fake inference closure receives.
private actor TokenRecorder {
    var seen: [[Int32]] = []
    func record(_ ids: [Int32]) { seen.append(ids) }
}

/// A pooled vector derived from the ids so two different inputs differ and
/// the raw vector is NOT unit-length (norm is checked after encoding).
private func fakePooled(_ ids: [Int32], dim: Int) -> [Float] {
    (0..<dim).map { d in Float((Int(ids[d % ids.count]) % 13) + 1 + d) }
}

private func norm(_ v: [Float]) -> Float {
    v.reduce(0) { $0 + $1 * $1 }.squareRoot()
}

private func spec(dim: Int, queryPrefix: String, docPrefix: String) -> EncoderModelSpec {
    EncoderModelSpec(
        modelID: "fake-w60", modelVersion: "0", dim: dim,
        queryPrefix: queryPrefix, docPrefix: docPrefix, pooling: .mean,
        tokenizerHash: "", windowWords: 60, overlapDivisor: 2, maxSpans: 32, maxSequence: 128)
}

@Suite("ProviderSpanEncoder over a fake inference closure", .scratchDirectory)
struct SpanEncoderFakeInferenceTests {

    @Test("encodeQuery applies the query prefix and returns a unit vector")
    func queryPrefixAndNorm() async throws {
        let recorder = TokenRecorder()
        let tokenizer = DeterministicTokenizer()
        let provider = MiniLMTextProvider(
            modelID: "fake-w60", modelVersion: "0", tokenizer: tokenizer,
            inference: { ids in await recorder.record(ids); return fakePooled(ids, dim: 8) })
        let encoder = ProviderSpanEncoder(
            spec: spec(dim: 8, queryPrefix: "query: ", docPrefix: "passage: "),
            inference: EmbeddingProviderSpanInference(provider), batchSize: 2)

        let vector = try await encoder.encodeQuery("painting in brazil")
        #expect(vector.count == 8)
        #expect(abs(norm(vector) - 1) < 1e-5)
        // The closure must have seen the ids of the PREFIXED text.
        #expect(await recorder.seen == [tokenizer.tokenize("query: painting in brazil")])
        #expect(await recorder.seen.first != tokenizer.tokenize("painting in brazil"))
    }

    @Test("encodeSpans prefixes every span, keeps order across batch boundaries, normalises each")
    func spansPrefixOrderAndNorm() async throws {
        let recorder = TokenRecorder()
        let tokenizer = DeterministicTokenizer()
        let provider = MiniLMTextProvider(
            modelID: "fake-w60", modelVersion: "0", tokenizer: tokenizer,
            inference: { ids in await recorder.record(ids); return fakePooled(ids, dim: 8) })
        let encoder = ProviderSpanEncoder(
            spec: spec(dim: 8, queryPrefix: "query: ", docPrefix: "passage: "),
            inference: EmbeddingProviderSpanInference(provider), batchSize: 2)

        let spans = ["one two", "three four", "five"]      // 3 spans, batch 2 → 2 + 1
        let vectors = try await encoder.encodeSpans(spans)
        #expect(vectors.count == 3)
        for v in vectors { #expect(abs(norm(v) - 1) < 1e-5) }
        #expect(await recorder.seen == spans.map { tokenizer.tokenize("passage: " + $0) })
        // Distinct spans → distinct vectors (the fake keys off the ids).
        #expect(vectors[0] != vectors[1])
    }

    @Test("MOOTX01_ENCODE_THREADS reads as a positive integer and nothing else")
    func threadSettingParses() {
        #expect(SpanEncoderThreads.environmentKey == "MOOTX01_ENCODE_THREADS")
        #expect(SpanEncoderThreads.configured(environment: ["MOOTX01_ENCODE_THREADS": "6"]) == 6)
        #expect(SpanEncoderThreads.configured(environment: ["MOOTX01_ENCODE_THREADS": " 12 "]) == 12)
        #expect(SpanEncoderThreads.configured(environment: ["MOOTX01_ENCODE_THREADS": "0"]) == nil)
        #expect(SpanEncoderThreads.configured(environment: ["MOOTX01_ENCODE_THREADS": "many"]) == nil)
        #expect(SpanEncoderThreads.configured(environment: ["MOOTX01_ENCODE_THREADS": ""]) == nil)
        #expect(SpanEncoderThreads.configured(environment: [:]) == nil)
    }

    @Test("an empty span encodes to the zero vector, not a throw")
    func emptySpanIsZero() async throws {
        let provider = MiniLMTextProvider(
            modelID: "fake-w60", modelVersion: "0",
            inference: { ids in fakePooled(ids, dim: 8) })
        let encoder = ProviderSpanEncoder(
            spec: spec(dim: 8, queryPrefix: "", docPrefix: ""),
            inference: EmbeddingProviderSpanInference(provider))
        let vectors = try await encoder.encodeSpans([""])
        #expect(vectors == [[Float](repeating: 0, count: 8)])
    }

    @Test("a seam vector of the wrong dimension is inferenceFailed")
    func dimensionMismatchThrows() async {
        let provider = MiniLMTextProvider(
            modelID: "fake-w60", modelVersion: "0",
            inference: { ids in fakePooled(ids, dim: 8) })
        let encoder = ProviderSpanEncoder(
            spec: spec(dim: 9, queryPrefix: "", docPrefix: ""),
            inference: EmbeddingProviderSpanInference(provider))
        await #expect(throws: EncoderError.self) {
            _ = try await encoder.encodeQuery("x")
        }
    }
}

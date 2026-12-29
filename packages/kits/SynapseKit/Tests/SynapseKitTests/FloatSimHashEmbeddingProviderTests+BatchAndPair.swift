// FloatSimHashEmbeddingProviderTests+BatchAndPair.swift
//
// FloatSimHashEmbeddingProvider embedBatch and embedPair. The suite:
// FloatSimHashEmbeddingProviderTests.swift.

import Testing
import SubstrateML
import EngramLib
@testable import SynapseKit

extension FloatSimHashEmbeddingProviderTests {
    /// Default `embedBatch` impl iterates `embed` sequentially.
    /// Verify count preservation, empty-entry contract (`Engram.zero`
    /// per the trait contract), and that non-empty entries return
    /// non-zero engrams.
    @Test func testEmbedBatchDefaultImplHandlesMixedEmptyAndNonEmpty() async throws {
        let provider = FloatSimHashEmbeddingProvider(
            modelID: "minilm-v6", modelVersion: "1.0.0",
            projectionSeed: 0x4D49_4E4C_4D_5F76_31,
            inference: Self.minilmInference)

        // Empty input array -> empty output.
        let empty = try await provider.embedBatch([])
        #expect(empty.isEmpty)

        // Mixed array: count preserved, empty entries -> Engram.zero,
        // non-empty entries -> non-zero (constant inference vector
        // projects to a fixed non-zero engram).
        let texts = ["alpha", "", "beta", ""]
        let batch = try await provider.embedBatch(texts)
        #expect(batch.count == texts.count)
        #expect(batch[0] != Engram.zero, "non-empty input must yield non-zero engram")
        #expect(batch[1] == Engram.zero, "empty input must yield Engram.zero")
        #expect(batch[2] != Engram.zero)
        #expect(batch[3] == Engram.zero)
        #expect(batch[0] == batch[2], "constant inference -> two non-empty inputs project identically")
    }

    /// `embedPair` runs the inference closure once and returns both lanes
    /// from that one vector: the engram equals `embed`'s and the floats equal
    /// `embedFloat`'s. The counter is an actor so the @Sendable closure can
    /// record each call.
    @Test func testEmbedPairRunsInferenceOnce() async throws {
        actor CallCounter {
            var calls = 0
            func record() { calls += 1 }
        }
        let counter = CallCounter()
        let provider = FloatSimHashEmbeddingProvider(
            modelID: "counted", modelVersion: "1.0.0",
            projectionSeed: 0x4D49_4E4C_4D_5F76_31,
            inference: { text in
                await counter.record()
                return [Float(text.count), 0.25, -0.5, 1.0]
            })

        let pair = try await provider.embedPair("alpha")
        let calls = await counter.calls
        #expect(calls == 1, "embedPair must run inference once; got \(calls) calls")

        let engram = try await provider.embed("alpha")
        let floats = try await provider.embedFloat("alpha")
        #expect(pair.engram == engram, "embedPair's engram must equal embed's")
        #expect(pair.floats == floats, "embedPair's floats must equal embedFloat's")
        #expect(pair.floats == [5, 0.25, -0.5, 1.0])
    }

    /// `embedPair` on the empty string returns `(Engram.zero, [])` without
    /// running the inference closure, matching `embed` and `embedFloat`.
    @Test func testEmbedPairEmptyInputDoesNotInvokeInference() async throws {
        struct ShouldNotRun: Error {}
        let provider = FloatSimHashEmbeddingProvider(
            modelID: "guarded", modelVersion: "1.0.0",
            projectionSeed: 0xBEEF,
            inference: { _ in throw ShouldNotRun() })
        let pair = try await provider.embedPair("")
        #expect(pair.engram == Engram.zero)
        #expect(pair.floats.isEmpty)
    }

    /// An inference failure in `embedPair` propagates, as it does from `embed`.
    @Test func testEmbedPairInferenceFailurePropagates() async throws {
        struct InferenceFailed: Error {}
        let provider = FloatSimHashEmbeddingProvider(
            modelID: "failing", modelVersion: "1.0.0",
            projectionSeed: 0xBEEF,
            inference: { _ in throw InferenceFailed() })
        await #expect(throws: InferenceFailed.self) {
            _ = try await provider.embedPair("alpha")
        }
    }
}

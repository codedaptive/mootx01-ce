import Foundation
import Testing
import CorpusKit
import GeniusLocusKitTestSupport
@_spi(Testing) @testable import GeniusLocusKit

@Suite struct SpanEncodeFailingTests {
    private let now = Date(timeIntervalSince1970: 1_790_000_000)

    private func failingEstate(owner: String, drawers: Int) async throws -> (GeniusLocusKit, EstateHandle) {
        let (kit, handle, _, _) = try await makeKit(owner: owner)
        try await kit.provisionEmbeddingProvider(GeniusLocusKit.encoderProviderID, for: handle)
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        await kit.setTestEncoderBatchRead { _ in 8 }
        await kit.installSpanEncoderForTesting(ScriptedSpanEncoder(failure: .inferenceFailed("x")), for: handle)
        for index in 0..<drawers {
            try await captureDrawer(kit, handle, tag: "failing-\(index)")
        }
        return (kit, handle)
    }

    @Test func encodeFailingDrainDetailNamesCountAndKind() async throws {
        let (kit, handle) = try await failingEstate(owner: "span-failing-count", drawers: 3)
        _ = try await kit.runSpanEncodeBatch(handle: handle, now: now)
        _ = try await kit.runSpanEncodeBatch(handle: handle, now: now)
        let statuses = try await kit.drainStatuses(handle, now: now)
        let span = try #require(statuses.first { $0.name == DrainStatus.spanEncodeName })
        let facts = try #require(statuses.first { $0.name == DrainStatus.factVectorsName })
        #expect(span.pending == 3)
        #expect(span.detail == "model: minilm-l6-v2-w60 on gpu; encode failing: 3 (inference failed)")
        #expect(facts.detail == "model: minilm-l6-v2-w60 on gpu; encode failing: 3 (inference failed)")
        try await kit.close(handle)
    }

    @Test func encodeFailingTokenClearsWhenABatchEncodes() async throws {
        let (kit, handle) = try await failingEstate(owner: "span-failing-clears", drawers: 3)
        _ = try await kit.runSpanEncodeBatch(handle: handle, now: now)
        let failing = try await kit.drainStatuses(handle, now: now)
        let failingSpan = try #require(failing.first { $0.name == DrainStatus.spanEncodeName })
        let failingFacts = try #require(failing.first { $0.name == DrainStatus.factVectorsName })
        #expect(failingSpan.detail == "model: minilm-l6-v2-w60 on gpu; encode failing: 3 (inference failed)")
        #expect(failingFacts.detail == "model: minilm-l6-v2-w60 on gpu; encode failing: 3 (inference failed)")
        await kit.installSpanEncoderForTesting(ScriptedSpanEncoder(), for: handle)
        _ = try await kit.runSpanEncodeBatch(handle: handle, now: now)
        let recovered = try await kit.drainStatuses(handle, now: now)
        let span = try #require(recovered.first { $0.name == DrainStatus.spanEncodeName })
        let facts = try #require(recovered.first { $0.name == DrainStatus.factVectorsName })
        #expect(span.pending == 0)
        #expect(span.detail == "model: minilm-l6-v2-w60 on gpu")
        #expect(facts.detail == "model: minilm-l6-v2-w60 on gpu")
        try await kit.close(handle)
    }
}

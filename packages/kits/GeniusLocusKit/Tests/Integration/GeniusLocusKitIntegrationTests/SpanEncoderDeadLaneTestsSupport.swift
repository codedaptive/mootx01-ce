import Foundation
import Testing
import CorpusKit
import SynapseKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// SpanEncoderDeadLaneTests support: the model directory and the encoder builds the suite's tests count, the
// rerank fakes of the query cases and the delayed encoder of the reopen case.

final class DeadLaneDirectory: ModelDirectoryResolving, @unchecked Sendable {
    private let lock = NSLock()
    private var requests: [String] = []
    var count: Int { lock.withLock { requests.count } }
    func encoderModelDirectory(for modelID: String) -> URL? {
        lock.withLock { requests.append(modelID) }
        return URL(fileURLWithPath: "/test-model")
    }
}

actor DeadLaneBuilds {
    private(set) var count = 0
    func fail(_ error: EncoderError) throws -> any SpanEncoder {
        count += 1
        throw error
    }
    func make(_ spec: EncoderModelSpec) -> any SpanEncoder {
        count += 1
        return ScriptedSpanEncoder(spec: spec)
    }
    func mark() { count += 1 }
}

struct DeadLaneRerankEncoder: SpanRerankEncoding {
    let modelID = "test-model"
    func encodeQuery(_ text: String) async throws -> [Float] { [] }
}

struct DeadLaneSpanVectors: SpanVectorReading {
    func spanVectors(itemIDs: [String], modelID: String) async throws -> [String: [SpanRerankVector]] { [:] }
}

actor DelayedDeadLaneEncoder: SpanEncoder {
    nonisolated let spec: EncoderModelSpec = .floor
    let entries: AsyncStream<Void>.Continuation
    let release: AsyncStream<Void>

    init(entries: AsyncStream<Void>.Continuation, release: AsyncStream<Void>) {
        self.entries = entries
        self.release = release
    }

    func encodeQuery(_ text: String) async throws -> [Float] {
        if text == "late" {
            entries.yield(())
            for await _ in release {}
        }
        throw EncoderError.modelDead("old open")
    }

    func encodeSpans(_ spans: [String]) async throws -> [[Float]] { [] }
    func computePlacement() async -> ComputePlacement? { nil }
    func reattemptEngine() async {}
}

import CorpusKit
import Foundation
@_spi(Testing) import GeniusLocusKit
import ServingLib
import Testing
@testable import AriaMCP

private actor SuspendedEncoder: SpanEncoder {
    nonisolated let spec = EncoderModelSpec.floor
    private(set) var entered = false
    private(set) var released = false
    private var continuation: CheckedContinuation<Void, Never>?

    func encodeQuery(_ text: String) async throws -> [Float] {
        Array(repeating: 0, count: spec.dim)
    }

    func encodeSpans(_ spans: [String]) async throws -> [[Float]] {
        entered = true
        if !released {
            await withCheckedContinuation { continuation = $0 }
        }
        return spans.map { _ in [1] + Array(repeating: 0, count: spec.dim - 1) }
    }

    func release() {
        released = true
        continuation?.resume()
        continuation = nil
    }
}

private actor DutyGateReply {
    private(set) var finished = false
    private(set) var response: JSONRPCResponse?

    func store(_ response: JSONRPCResponse?) {
        self.response = response
        finished = true
    }
}

@Suite struct DutyGateTests {
    @Test func recallDoesNotWaitOnDrain() async throws {
        let fixture = try await FirstPartyEstateFixture.open(
            owner: "duty-gate", posture: .live, content: "harbour duty gate test")
        let kit = fixture.kit
        let handle = fixture.handle
        let encoder = SuspendedEncoder()
        defer { Task { await encoder.release(); try? await kit.close(handle) } }
        try await kit.provisionEmbeddingProvider("encoder", for: handle)
        await kit.installSpanEncoderForTesting(encoder, for: handle)
        let now = Date()
        try #require(try await kit.enqueueDuty(.spanEncode, in: handle, now: now))
        let drain = Task { try await kit.drainDuty(.spanEncode, in: handle, now: now) }
        defer { drain.cancel() }

        let clock = ContinuousClock()
        let deadline = clock.now.advanced(by: .seconds(30))
        while !(await encoder.entered) && clock.now < deadline {
            try await Task.sleep(for: .milliseconds(20))
        }
        try #require(await encoder.entered, "encoder did not enter")

        let dispatcher = ARIA_MCPDispatcher(
            info: .init(name: "aria-mcp-test", version: "test"),
            tooling: ToolDispatcher(kit: kit, handle: handle))
        let reply = DutyGateReply()
        let recall = Task {
            let response = await dispatcher.handle(JSONRPCRequest(id: .integer(1), method: "tools/call", params: .object([
                "name": .string("moot_fact_search"),
                "arguments": .object(["query": .string("harbour")]),
            ])))
            await reply.store(response)
        }
        defer { recall.cancel() }
        let replyDeadline = clock.now.advanced(by: .seconds(30))
        while !(await reply.finished) && clock.now < replyDeadline {
            try await Task.sleep(for: .milliseconds(20))
        }
        let finishedWhileBlocked = await reply.finished
        let response = await reply.response
        await encoder.release()
        #expect(finishedWhileBlocked, "recall did not answer while the encoder was suspended")
        let result = try #require(response)
        guard case .result(let value) = result.payload else {
            Issue.record("fact search returned a JSON-RPC error")
            return
        }
        #expect(value.objectValue?["isError"] != .bool(true))
    }
}
